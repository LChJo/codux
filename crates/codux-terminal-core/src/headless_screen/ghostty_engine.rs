use super::*;
use crate::ghostty_ffi::{CoreTerminal, FfiError, NativeCell, NativeEffect};

pub(super) struct GhosttyEngine {
    terminal: CoreTerminal,
    native_path: Option<std::path::PathBuf>,
    scrollback: usize,
    hidden_primary_cap: Option<usize>,
    selection_epoch: u64,
    responder: Option<TerminalPtyResponder>,
    event_sink: Option<TerminalScreenEventSink>,
    query_parser: alacritty_terminal::vte::Parser,
    query_policy: QueryPolicy,
    effects: Vec<ScreenEffect>,
}

impl GhosttyEngine {
    pub(super) fn new(
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
        path: Option<&std::path::Path>,
    ) -> Result<Self, FfiError> {
        Ok(Self {
            terminal: CoreTerminal::new(dimension(cols), dimension(rows), scrollback, path)?,
            native_path: path.map(std::path::Path::to_path_buf),
            scrollback,
            hidden_primary_cap: None,
            selection_epoch: next_selection_epoch(),
            responder,
            event_sink: None,
            query_parser: alacritty_terminal::vte::Parser::new(),
            query_policy: QueryPolicy::default(),
            effects: Vec::new(),
        })
    }

    fn history(&self) -> usize {
        let physical = native(self.terminal.scrollback());
        if physical == 0 {
            return 0;
        }
        physical.saturating_sub(native(self.terminal.history_origin())).min(self.scrollback)
    }

    fn constrain_viewport(&mut self) {
        if !native(self.terminal.alternate()) {
            let physical = native(self.terminal.scrollback());
            let cap = self
                .hidden_primary_cap
                .take()
                .unwrap_or(self.scrollback)
                .min(self.scrollback);
            let first = physical.saturating_sub(cap);
            // Constrain the exposed history to the retained row boundary.
            if first > native(self.terminal.history_origin()) {
                native(self.terminal.set_history_origin(first));
            }
        }
        if native(self.terminal.display_offset()) > self.history() {
            self.scroll_to_offset(self.history());
        }
    }

    fn feed(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(PROCESS_CHUNK_BYTES) {
            let mut remaining = chunk;
            while !remaining.is_empty() {
                self.query_policy.stop = false;
                self.query_policy.cursor_query = false;
                self.query_policy.size_query = None;
                self.query_policy.screen_switch = false;
                let consumed = self
                    .query_parser
                    .advance_until_terminated(&mut self.query_policy, remaining);
                assert!(consumed > 0, "VT metadata parser must make progress");
                if self.query_policy.screen_switch {
                    native(self.terminal.write(&remaining[..consumed - 1]));
                    self.constrain_viewport();
                    native(self.terminal.write(&remaining[consumed - 1..consumed]));
                    self.constrain_viewport();
                } else {
                    native(self.terminal.write(&remaining[..consumed]));
                }
                // Each policy boundary ends at a complete OSC or relevant CSI.
                // All state reads and reply normalization happen outside C callbacks.
                let mut clipboard = std::mem::take(&mut self.query_policy.clipboard);
                for effect in self.terminal.drain_effects() {
                    let effect = match effect {
                        NativeEffect::Write(bytes) => {
                            if is_color_reply(&bytes) {
                                continue;
                            }
                            let Some(bytes) =
                                compatible_reply(bytes, &self.query_policy, &self.terminal)
                            else {
                                continue;
                            };
                            NativeEffect::Write(bytes)
                        }
                        NativeEffect::ClipboardStore(text) => {
                            if let Some(i) = clipboard.iter().position(|allowed| allowed == &text) {
                                clipboard.remove(i);
                            } else {
                                continue;
                            }
                            NativeEffect::ClipboardStore(text)
                        }
                        effect => effect,
                    };
                    self.effects.push(ScreenEffect::Native(effect));
                }
                self.effects.extend(
                    self.query_policy
                        .requests
                        .drain(..)
                        .map(ScreenEffect::Color),
                );
                if let Some(size) = self.query_policy.size_query.take() {
                    self.effects.push(ScreenEffect::Size(size));
                }
                remaining = &remaining[consumed..];
            }
        }
        self.constrain_viewport();
    }
    fn feed_internal(&mut self, bytes: &[u8]) {
        self.feed(bytes);
        self.finish_feed(false);
    }

    // Screen coordinates are independent of the user's viewport.
    fn encoded_row(&self, row: usize, wrapped: bool) -> String {
        let cols = self.size().0;
        let cells: Vec<_> = (0..cols)
            .map(|col| {
                let cell = native(self.terminal.screen_cell(row, col));
                let style = native_cell_style(&cell);
                (cell, style)
            })
            .collect();
        let last = if wrapped {
            cols
        } else {
            cells
                .iter()
                .rposition(|(cell, style)| {
                    !cell.text.trim().is_empty() || *style != SnapshotCellStyle::default()
                })
                .map_or(0, |col| col + 1)
        };
        let mut data = String::new();
        let mut style = SnapshotCellStyle::default();
        for (cell, next) in cells.into_iter().take(last) {
            if cell.wide >= 2 {
                continue;
            }
            if next != style {
                if next.link != style.link {
                    data.push_str(&snapshot_link_osc(next.link.as_deref()));
                }
                data.push_str(&snapshot_style_sgr(next.clone()));
                style = next;
            }
            if cell.text.is_empty() {
                data.push(' ');
            } else {
                data.push_str(&terminal_snapshot_text(&cell.text));
            }
        }
        if style.link.is_some() {
            data.push_str(&snapshot_link_osc(None));
        }
        if style != SnapshotCellStyle::default() {
            data.push_str("\x1b[0m");
        }
        data
    }

    fn viewport_cells(&self) -> (Vec<TerminalScreenCellSnapshot>, Vec<bool>) {
        let (cols, rows) = self.size();
        let mut cells = Vec::new();
        let mut wrapped = Vec::with_capacity(rows);
        for row in 0..rows {
            wrapped.push(native(self.terminal.wrapped(row)));
            for col in 0..cols {
                if let Some(cell) = snapshot_cell(row, col, native(self.terminal.cell(row, col))) {
                    cells.push(cell);
                }
            }
        }
        (cells, wrapped)
    }
}

// Only canonical snapshot row anchors may be relocated. Use the VT parser
// so bytes inside OSC 8 links are never mistaken for cursor commands.
#[derive(Default)]
struct KeyframeCup {
    position: Option<(usize, usize)>,
    invalid: bool,
}

impl alacritty_terminal::vte::Perform for KeyframeCup {
    fn terminated(&self) -> bool {
        self.position.is_some() || self.invalid
    }

    fn csi_dispatch(
        &mut self,
        params: &alacritty_terminal::vte::Params,
        intermediates: &[u8],
        ignore: bool,
        action: char,
    ) {
        if !ignore && intermediates.is_empty() && action == 'm' {
            return;
        }
        if !ignore && intermediates == b"?" && action == 'h'
            && params.iter().eq([&[25][..]])
        {
            return;
        }
        if !ignore && intermediates.is_empty() && action == 'H' {
            let mut params = params.iter();
            if let (Some([row]), Some([col]), None) =
                (params.next(), params.next(), params.next())
            {
                self.position = Some((*row as usize, *col as usize));
                return;
            }
        }
        self.invalid = true;
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], _: bool) {
        self.invalid = params.first() != Some(&b"8".as_slice());
    }

    fn execute(&mut self, _: u8) {
        self.invalid = true;
    }

    fn esc_dispatch(&mut self, _: &[u8], _: bool, byte: u8) {
        self.invalid = byte != b'\\';
    }
}

fn keyframe_anchors(bytes: &[u8]) -> Option<Vec<(usize, usize, usize, usize)>> {
    const RESET: &[u8] = b"\x1b[?25l\x1b[0m\x1b[H\x1b[2J";
    if !bytes.starts_with(b"\x1b[?1049l") {
        return None;
    }
    let mut offset = bytes.windows(RESET.len()).position(|w| w == RESET)? + RESET.len();
    let mut parser = alacritty_terminal::vte::Parser::new();
    let mut cups = Vec::new();
    while offset < bytes.len() {
        let mut cup = KeyframeCup::default();
        let consumed = parser.advance_until_terminated(&mut cup, &bytes[offset..]);
        if consumed == 0 || cup.invalid {
            return None;
        }
        if let Some((row, col)) = cup.position {
            let end = offset + consumed;
            let start = offset + bytes[offset..end].iter().rposition(|&b| b == 0x1b)?;
            cups.push((start, end, row, col));
        }
        offset += consumed;
    }
    let (_, end, _, _) = *cups.last()?;
    if !matches!(&bytes[end..], b"" | b"\x1b[?25h") {
        return None;
    }
    let row_anchors = &cups[..cups.len() - 1];
    if row_anchors.iter().any(|&(_, _, row, col)| row == 0 || col != 1)
        || row_anchors.windows(2).any(|w| w[0].2 >= w[1].2)
    {
        return None;
    }
    Some(cups)
}

// Alacritty only answers explicitly configured colors and resolves each color
// request at the feed barrier. Native palette defaults are not Codux theme colors.
// This parser tracks query metadata and OSC 52 eligibility, not a second screen.
struct QueryPolicy {
    colors: alacritty_terminal::term::color::Colors,
    requests: Vec<ColorRequest>,
    clipboard: Vec<String>,
    stop: bool,
    cursor_query: bool,
    size_query: Option<SizeQuery>,
    screen_switch: bool,
    urgency: bool,
}

impl Default for QueryPolicy {
    fn default() -> Self {
        Self {
            colors: Default::default(),
            requests: Vec::new(),
            clipboard: Vec::new(),
            stop: false,
            cursor_query: false,
            size_query: None,
            screen_switch: false,
            urgency: true,
        }
    }
}

impl alacritty_terminal::vte::Perform for QueryPolicy {
    fn terminated(&self) -> bool {
        self.stop
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], bell_terminated: bool) {
        self.stop = true;
        // Use the existing ANSI color/OSC52 interpretation rather than
        // maintaining another escape grammar or color parser.
        if !matches!(
            params.first().copied(),
            Some(b"4" | b"10" | b"11" | b"12" | b"52" | b"104" | b"110" | b"111" | b"112")
        ) {
            return;
        }
        let mut sequence = b"\x1b]".to_vec();
        for (i, param) in params.iter().enumerate() {
            if i != 0 {
                sequence.push(b';');
            }
            sequence.extend_from_slice(param);
        }
        sequence.extend_from_slice(if bell_terminated { b"\x07" } else { b"\x1b\\" });
        let mut parser: Processor = Processor::new();
        parser.advance(self, &sequence);
    }

    fn csi_dispatch(
        &mut self,
        params: &alacritty_terminal::vte::Params,
        intermediates: &[u8],
        ignore: bool,
        action: char,
    ) {
        if ignore {
            return;
        }
        if matches!(action, 'h' | 'l')
            && intermediates == b"?"
            && params.iter().any(|p| matches!(p.first(), Some(47 | 1047 | 1049)))
        {
            self.stop = true;
            self.screen_switch = true;
        }
        if action == 'n'
            && intermediates.is_empty()
            && params.iter().next().and_then(|p| p.first()) == Some(&6)
        {
            self.stop = true;
            self.cursor_query = true;
        }
        if action == 't' && intermediates.is_empty() {
            self.size_query = match params.iter().next().and_then(|p| p.first()) {
                Some(14) => Some(SizeQuery::Pixels),
                Some(18) => Some(SizeQuery::Cells),
                _ => None,
            };
            self.stop |= self.size_query.is_some();
        }
        if action == 'p'
            && intermediates == b"?$"
            && params.iter().next().and_then(|p| p.first()) == Some(&1042)
        {
            self.stop = true;
        }
        if matches!(action, 'h' | 'l')
            && intermediates == b"?"
            && params.iter().any(|p| p.first() == Some(&1042))
        {
            self.stop = true;
            self.urgency = action == 'h';
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], ignore: bool, byte: u8) {
        if !ignore && intermediates.is_empty() && byte == b'c' {
            self.stop = true;
            self.urgency = true;
        }
    }
}
struct ColorRequest {
    prefix: String,
    index: usize,
    terminator: String,
}

enum SizeQuery {
    Pixels,
    Cells,
}

enum ScreenEffect {
    Native(NativeEffect),
    Color(ColorRequest),
    Size(SizeQuery),
}

impl alacritty_terminal::vte::ansi::Handler for QueryPolicy {
    fn set_color(&mut self, index: usize, color: alacritty_terminal::vte::ansi::Rgb) {
        if index < alacritty_terminal::term::color::COUNT {
            self.colors[index] = Some(color);
        }
    }

    fn reset_color(&mut self, index: usize) {
        if index < alacritty_terminal::term::color::COUNT {
            self.colors[index] = None;
        }
    }

    fn dynamic_color_sequence(&mut self, prefix: String, index: usize, terminator: &str) {
        self.requests.push(ColorRequest {
            prefix,
            index,
            terminator: terminator.to_owned(),
        });
    }

    fn clipboard_store(&mut self, selector: u8, base64: &[u8]) {
        if matches!(selector, b'c' | b'p' | b's')
            && let Ok(bytes) = general_purpose::STANDARD.decode(base64)
            && let Ok(text) = String::from_utf8(bytes)
        {
            self.clipboard.push(text);
        }
    }
}

fn is_color_reply(bytes: &[u8]) -> bool {
    [b"\x1b]4;".as_slice(), b"\x1b]10;", b"\x1b]11;", b"\x1b]12;"]
        .iter()
        .any(|prefix| bytes.starts_with(prefix))
}

// The pinned Alacritty 0.26.0 DA identity is part of the responder contract.
fn compatible_reply(
    bytes: Vec<u8>,
    policy: &QueryPolicy,
    terminal: &CoreTerminal,
) -> Option<Vec<u8>> {
    match bytes.as_slice() {
        b"\x1b[?62;22c" => return Some(b"\x1b[?6c".to_vec()),
        b"\x1b[>1;0;0c" => return Some(b"\x1b[>0;2600;1c".to_vec()),
        b"\x1bP!|00000000\x1b\\" | b"\x1bP>|libghostty\x1b\\" => return None,
        _ => {}
    }
    if let Some(mode) = bytes
        .strip_prefix(b"\x1b[")
        .and_then(|s| s.strip_suffix(b"$y"))
        && let Some((number, native_state)) = std::str::from_utf8(mode)
            .ok()
            .and_then(|s| s.split_once(';'))
    {
        let state = if let Some(private) = number.strip_prefix('?') {
            match private.parse::<u16>().ok()? {
                1 | 6 | 7 | 12 | 25 | 1000 | 1002 | 1003 | 1004 | 1005 | 1006 | 1007 | 1049
                | 2004 => native_state,
                1042 => {
                    if policy.urgency {
                        "1"
                    } else {
                        "2"
                    }
                }
                2026 => "2",
                _ => "0",
            }
        } else {
            match number.parse::<u16>().ok()? {
                4 | 20 => native_state,
                _ => "0",
            }
        };
        return Some(format!("\x1b[{number};{state}$y").into_bytes());
    }
    if bytes.starts_with(b"\x1b[?") && bytes.ends_with(b"R") {
        // Alacritty does not implement extended DECXCPR.
        return None;
    }
    if policy.cursor_query && bytes.starts_with(b"\x1b[") && bytes.ends_with(b"R") {
        // Codux reports the absolute screen row even in origin mode.
        let (row, col, _) = native(terminal.cursor());
        return Some(format!("\x1b[{};{}R", row + 1, col + 1).into_bytes());
    }
    Some(bytes)
}
fn dimension(value: usize) -> u16 {
    value.clamp(1, u16::MAX as usize) as u16
}

// A runtime failure terminates the worker rather than replaying bytes into a second engine.
fn native<T>(result: Result<T, FfiError>) -> T {
    result.expect("Ghostty VT operation failed")
}

fn color(value: [u8; 4]) -> TerminalScreenColor {
    match value[0] {
        1 => TerminalScreenColor::Indexed { index: value[1] },
        2 => TerminalScreenColor::Rgb {
            r: value[1],
            g: value[2],
            b: value[3],
        },
        _ => TerminalScreenColor::Default,
    }
}

fn native_cell_style(cell: &NativeCell) -> SnapshotCellStyle {
    let style = cell.style;
    let underline = match (style.flags >> 8) & 7 {
        1 => TerminalScreenUnderline::Single,
        2 => TerminalScreenUnderline::Double,
        3 => TerminalScreenUnderline::Curly,
        4 => TerminalScreenUnderline::Dotted,
        5 => TerminalScreenUnderline::Dashed,
        _ => TerminalScreenUnderline::None,
    };
    let underline_color = color(style.underline);
    let flag = |bit: u16| style.flags & (1u16 << bit) != 0;
    SnapshotCellStyle {
        fg: color(style.fg),
        bg: color(style.bg),
        bold: flag(0),
        italic: flag(1),
        dim: flag(2),
        underline,
        underline_color: (underline_color != TerminalScreenColor::Default)
            .then_some(underline_color),
        link: cell.link.clone(),
        inverse: flag(4),
        hidden: flag(5),
        strikeout: flag(6),
    }
}

fn snapshot_cell(row: usize, col: usize, cell: NativeCell) -> Option<TerminalScreenCellSnapshot> {
    if cell.wide >= 2 {
        return None;
    }
    let style = native_cell_style(&cell);
    if cell.text.trim().is_empty()
        && style.fg == TerminalScreenColor::Default
        && style.bg == TerminalScreenColor::Default
        && cell.style.flags & 0x0777 == 0
    {
        return None;
    }
    Some(TerminalScreenCellSnapshot {
        row: row as i32,
        col,
        text: if cell.text.is_empty() {
            " ".into()
        } else {
            cell.text
        },
        width: if cell.wide == 1 { 2 } else { 1 },
        fg: style.fg,
        bg: style.bg,
        bold: style.bold,
        italic: style.italic,
        dim: style.dim,
        underline: style.underline,
        underline_color: style.underline_color,
        link: style.link,
        inverse: style.inverse,
        hidden: style.hidden,
        strikeout: style.strikeout,
    })
}

impl VtEngine for GhosttyEngine {
    fn advance(&mut self, bytes: &[u8]) {
        self.feed(bytes);
    }
    fn prepare_keyframe(&self, bytes: &[u8]) -> Option<Vec<u8>> {
        if bytes.is_ascii() {
            return None;
        }
        let anchors = keyframe_anchors(bytes)?;
        if anchors.len() < 3 || !self.terminal.mode(7).ok()? || self.terminal.mode(6).ok()? {
            return None;
        }
        let (cols, rows) = self.size();
        let (first, _, _, _) = *anchors.first()?;
        // Measure native glyph placement in an isolated grid. A keyframe
        // may only shift following row anchors if every row still fits;
        // visible replacement must never push content into scrollback.
        let mut trial = CoreTerminal::new(
            dimension(cols),
            dimension(rows),
            500,
            self.native_path.as_deref(),
        )
        .ok()?;
        trial.write(&bytes[..first]).ok()?;
        let mut prepared = bytes[..first].to_vec();
        let mut shift = 0;
        let mut previous_end = 0;
        let mut row_shifts = Vec::new();
        for (index, &(_, end, row, col)) in anchors.iter().enumerate() {
            let last = index + 1 == anchors.len();
            let cursor_shift = row_shifts.iter().rev().find(|&&(source, _)| source <= row)
                .map_or(0, |&(_, shift)| shift);
            let mut target_row = row.checked_add(if last { cursor_shift } else { shift })?;
            if !last && target_row <= previous_end {
                shift += previous_end + 1 - target_row;
                target_row = previous_end + 1;
            }
            if !last {
                row_shifts.push((row, shift));
            }
            if target_row == 0 || target_row > rows || col == 0 || col > cols {
                return None;
            }
            let next = anchors.get(index + 1).map_or(bytes.len(), |a| a.0);
            let start = prepared.len();
            prepared.extend_from_slice(format!("\x1b[{target_row};{col}H").as_bytes());
            prepared.extend_from_slice(&bytes[end..next]);
            trial.write(&prepared[start..]).ok()?;
            if trial.scrollback().ok()? != 0 {
                return None;
            }
            previous_end = trial.cursor().ok()?.0 + 1;
        }
        (shift != 0).then_some(prepared)
    }
    fn finish_feed(&mut self, answer_queries: bool) {
        let effects = std::mem::take(&mut self.effects);
        if !answer_queries {
            return;
        }
        for effect in effects {
            match effect {
                ScreenEffect::Native(NativeEffect::Write(bytes)) => {
                    if let Some(responder) = &self.responder {
                        responder(&bytes);
                    }
                }
                ScreenEffect::Native(NativeEffect::Bell) => {
                    if let Some(sink) = &self.event_sink {
                        sink(TerminalScreenEvent::Bell);
                    }
                }
                ScreenEffect::Native(NativeEffect::ClipboardStore(text)) => {
                    if let Some(sink) = &self.event_sink {
                        sink(TerminalScreenEvent::ClipboardStore(text));
                    }
                }
                ScreenEffect::Size(query) => {
                    if let Some(responder) = &self.responder {
                        let (cols, rows) = self.size();
                        let reply = match query {
                            SizeQuery::Pixels => format!(
                                "\x1b[4;{};{}t",
                                rows * TERMINAL_CELL_HEIGHT_PX as usize,
                                cols * TERMINAL_CELL_WIDTH_PX as usize
                            ),
                            SizeQuery::Cells => format!("\x1b[8;{rows};{cols}t"),
                        };
                        responder(reply.as_bytes());
                    }
                }
                ScreenEffect::Color(request) => {
                    if request.index < alacritty_terminal::term::color::COUNT
                        && let (Some(responder), Some(color)) =
                            (&self.responder, self.query_policy.colors[request.index])
                    {
                        responder(
                            format!(
                                "\x1b]{};{}{}",
                                request.prefix,
                                osc_color_payload((color.r, color.g, color.b)),
                                request.terminator
                            )
                            .as_bytes(),
                        );
                    }
                }
            }
        }
    }
    fn set_event_sink(&mut self, sink: TerminalScreenEventSink) {
        self.event_sink = Some(sink);
    }
    fn set_query_colors(&mut self, colors: Option<TerminalQueryColors>) {
        let sequence = match colors {
            Some(colors) => format!(
                "\x1b]10;{}\x1b\\\x1b]11;{}\x1b\\",
                osc_color_payload(colors.foreground),
                osc_color_payload(colors.background),
            ),
            None => "\x1b]110\x1b\\\x1b]111\x1b\\".to_string(),
        };
        self.feed(sequence.as_bytes());
        self.finish_feed(false);
    }
    fn set_alternate_screen(&mut self, alternate: bool) {
        if alternate != self.input_mode().alternate_screen {
            self.feed_internal(if alternate {
                b"\x1b[?1049h"
            } else {
                b"\x1b[?1049l"
            });
        }
    }
    fn reset_visible_grid(&mut self) {
        self.feed_internal(b"\x1b[2J");
    }
    fn restore_visible_wrapped_rows(&mut self, wrapped_rows: &[bool]) {
        let (_, rows) = self.size();
        let history = native(self.terminal.scrollback());
        if (0..rows).all(|row| {
            native(self.terminal.screen_wrapped(history + row))
                == wrapped_rows.get(row).copied().unwrap_or(false)
        }) {
            return;
        }
        // The C ABI reads, but does not set, row wrap flags. Repaint logical
        // runs using autowrap, not cursor movement between their physical rows.
        let (cursor_row, cursor_col, _) = native(self.terminal.cursor());
        let mut data = String::from("\x1b[0m\x1b[H\x1b[2J");
        let mut continued = false;
        for row in 0..rows {
            if !continued {
                data.push_str(&format!("\x1b[{};1H", row + 1));
            }
            let wrapped = wrapped_rows.get(row).copied().unwrap_or(false) && row + 1 < rows;
            let encoded = self.encoded_row(history + row, wrapped);
            if encoded.is_empty() && continued {
                data.push(' ');
            } else {
                data.push_str(&encoded);
            }
            continued = wrapped;
        }
        data.push_str(&format!("\x1b[{};{}H", cursor_row + 1, cursor_col + 1));
        self.feed_internal(data.as_bytes());
    }
    fn size(&self) -> (usize, usize) {
        native(self.terminal.size())
    }
    fn cursor_buffer_position(&self) -> (i32, usize) {
        let (row, col, _) = native(self.terminal.cursor());
        // Intercepts use retained-buffer coordinates, independent of viewport offset.
        ((self.history() + row) as i32, col)
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        native(self.terminal.resize(
            dimension(cols),
            dimension(rows),
            TERMINAL_CELL_WIDTH_PX,
            TERMINAL_CELL_HEIGHT_PX,
        ));
        self.selection_epoch = next_selection_epoch();
        self.constrain_viewport();
    }
    fn set_scrollback(&mut self, scrollback: usize) {
        if native(self.terminal.alternate()) {
            self.hidden_primary_cap = Some(
                self.hidden_primary_cap
                    .unwrap_or(self.scrollback)
                    .min(scrollback),
            );
        } else {
            self.constrain_viewport();
        }
        native(self.terminal.set_scrollback(scrollback));
        self.scrollback = scrollback;
        self.selection_epoch = next_selection_epoch();
        self.constrain_viewport();
    }
    fn scroll_lines(&mut self, lines: i32) {
        let offset = self.display_offset().saturating_add_signed(lines as isize);
        self.scroll_to_offset(offset);
    }
    fn scroll_to_bottom(&mut self) {
        self.scroll_to_offset(0);
    }
    fn scroll_to_offset(&mut self, offset: usize) {
        native(self.terminal.scroll_to(offset.min(self.history())));
    }
    fn display_offset(&self) -> usize {
        native(self.terminal.display_offset()).min(self.history())
    }
    fn input_mode(&self) -> TerminalInputMode {
        let mode = |number| native(self.terminal.mode(number));
        let mouse_motion = mode(1003);
        let mouse_drag = mode(1002);
        TerminalInputMode {
            application_cursor: mode(1),
            alternate_screen: native(self.terminal.alternate()),
            alternate_scroll: mode(1007),
            bracketed_paste: mode(2004),
            focus_in_out: mode(1004),
            mouse_tracking: mode(1000) || mouse_drag || mouse_motion,
            mouse_motion,
            mouse_drag,
            sgr_mouse: mode(1006),
            utf8_mouse: mode(1005),
            kitty_flags: native(self.terminal.kitty_flags()),
        }
    }
    fn has_history_above_viewport(&self) -> bool {
        self.history() > self.display_offset()
    }
    fn total_lines(&self) -> usize {
        self.history() + self.size().1
    }
    fn primary_history(&self) -> Option<(usize, Vec<(String, bool)>)> {
        if self.input_mode().alternate_screen {
            return None;
        }
        let native_history = native(self.terminal.scrollback());
        let first = native_history - self.history();
        Some((
            self.display_offset(),
            (first..native_history)
                .map(|row| {
                    let wrapped = native(self.terminal.screen_wrapped(row));
                    (self.encoded_row(row, wrapped), wrapped)
                })
                .collect(),
        ))
    }
    // Native page eviction does not provide a retained-origin proof.
    fn primary_origin_complete(&self) -> bool {
        false
    }
    fn selection_epoch(&self) -> u64 {
        self.selection_epoch
    }
    fn parsed_history_export(&self, max_chars: usize, max_lines: usize) -> TerminalHistoryExport {
        const PREFIX: &str = "\x1b[?1049l\x1b[0m\x1b[H";
        let native_history = native(self.terminal.scrollback());
        let end = native_history + self.size().1;
        let first = (native_history - self.history()).max(end.saturating_sub(max_lines));
        let line_limit_truncated = first > 0;
        let mut char_limit_truncated = max_chars < PREFIX.len();
        if char_limit_truncated || max_lines == 0 {
            return TerminalHistoryExport {
                data: String::new(),
                line_limit_truncated,
                char_limit_truncated,
            };
        }
        let mut retained = Vec::new();
        let mut chars = PREFIX.len();
        for row in (first..end).rev() {
            let wrapped = native(self.terminal.screen_wrapped(row));
            let mut encoded = self.encoded_row(row, wrapped);
            if row + 1 < end && !wrapped {
                encoded.push_str("\r\n");
            }
            let len = encoded.chars().count();
            if chars.saturating_add(len) > max_chars {
                char_limit_truncated = true;
                break;
            }
            chars += len;
            retained.push(encoded);
        }
        let mut data = String::from(PREFIX);
        for row in retained.iter().rev() {
            data.push_str(row);
        }
        TerminalHistoryExport {
            data,
            line_limit_truncated,
            char_limit_truncated,
        }
    }
    fn selection_span(
        &self,
        _line: i32,
        _col: usize,
        _kind: TerminalSelectionSpanKind,
    ) -> Option<TerminalSelectionSpan> {
        None
    }
    fn snapshot(&mut self, scroll_pixel_offset: f64, include_data: bool) -> TerminalScreenSnapshot {
        let (cols, rows) = self.size();
        let display_offset = self.display_offset();
        let input_mode = self.input_mode();
        let (cells, wrapped_rows) = self.viewport_cells();
        let (row, col, visible) = native(self.terminal.cursor());
        let row = row.saturating_add(display_offset);
        let cursor_in_viewport = row < rows;
        // The shared DTO locates a cursor on a wide character at its leading cell.
        let col = if cursor_in_viewport
            && cells
                .iter()
                .any(|cell| cell.row == row as i32 && cell.width == 2 && cell.col + 1 == col)
        {
            col - 1
        } else {
            col
        };
        let cursor = TerminalScreenCursorSnapshot {
            row: if cursor_in_viewport { row } else { 0 },
            col: if cursor_in_viewport {
                col.min(cols - 1)
            } else {
                0
            },
            visible: cursor_in_viewport && visible,
            shape: if !visible {
                TerminalScreenCursorShape::Block
            } else {
                match native(self.terminal.cursor_shape()) {
                    0 => TerminalScreenCursorShape::Beam,
                    2 => TerminalScreenCursorShape::Underline,
                    3 => TerminalScreenCursorShape::HollowBlock,
                    _ => TerminalScreenCursorShape::Block,
                }
            },
        };
        let data = if include_data {
            let mut data = terminal_keyframe_mode_prefix(&input_mode);
            data.push_str(&terminal_snapshot_data(
                cols,
                rows,
                &cells,
                &cursor,
                cursor_in_viewport,
            ));
            data
        } else {
            String::new()
        };
        TerminalScreenSnapshot {
            data,
            cols,
            rows,
            total_lines: self.total_lines(),
            display_offset,
            scroll_pixel_offset,
            application_cursor: input_mode.application_cursor,
            input_mode,
            title: native(self.terminal.title()),
            wrapped_rows,
            cells,
            cursor,
            ..Default::default()
        }
    }
    fn clear(&mut self) {
        let colors = match (
            self.query_policy.colors[NamedColor::Foreground],
            self.query_policy.colors[NamedColor::Background],
        ) {
            (Some(fg), Some(bg)) => Some(TerminalQueryColors {
                foreground: (fg.r, fg.g, fg.b),
                background: (bg.r, bg.g, bg.b),
            }),
            _ => None,
        };
        self.feed(b"\x1bc\x1b[3J");
        self.finish_feed(false);
        self.query_parser = alacritty_terminal::vte::Parser::new();
        self.query_policy = QueryPolicy::default();
        self.set_query_colors(colors);
        self.selection_epoch = next_selection_epoch();
    }
    fn clear_keep_prompt(&mut self) {
        if self.input_mode().alternate_screen {
            return;
        }
        let (_, rows) = self.size();
        let (row, col, _) = native(self.terminal.cursor());
        self.scroll_to_bottom();
        self.feed_internal(b"\x1b[3J\x1b[H");
        if row > 0 {
            self.feed_internal(format!("\x1b[{row}M").as_bytes());
        }
        if rows > 1 {
            self.feed_internal(b"\x1b[2;1H\x1b[J");
        }
        self.feed_internal(format!("\x1b[1;{}H", col + 1).as_bytes());
        self.selection_epoch = next_selection_epoch();
    }
}
