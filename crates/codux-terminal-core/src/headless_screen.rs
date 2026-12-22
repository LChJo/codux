use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::grid::{Dimensions, Grid, Scroll};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Config as AlacrittyConfig, Term, TermMode};
use alacritty_terminal::vte::ansi::{Color, CursorShape, NamedColor, Processor};
use base64::{Engine as _, engine::general_purpose};
use serde::{Deserialize, Serialize};

use crate::TerminalInputMode;

#[cfg(feature = "ghostty-vt")]
mod ghostty_engine;
mod kitty_graphics;

pub use kitty_graphics::{TerminalImageFit, TerminalImageFormat};
use kitty_graphics::{KITTY_PREFIX, KittyContext, KittyGraphics};

/// Receives reply bytes the VT engine writes back to the PTY in response
/// to queries (DSR/CPR, DECRQM, DA, kitty keyboard, XTVERSION, ...).
/// Invoked on the screen worker thread.
pub type TerminalPtyResponder = Arc<dyn Fn(&[u8]) + Send + Sync>;

/// Transient engine events for the embedder (not screen state). Only live
/// output triggers them; replayed history never does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalScreenEvent {
    /// OSC 52 clipboard store, already base64-decoded by the engine.
    ClipboardStore(String),
    /// BEL / CSI bell.
    Bell,
}

pub type TerminalScreenEventSink = Arc<dyn Fn(TerminalScreenEvent) + Send + Sync>;

// Local-only identity of the retained row coordinate space. A new token
// means callers must not reuse row indices from the preceding grid.
fn next_selection_epoch() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

const PROCESS_CHUNK_BYTES: usize = 64 * 1024;
/// Nominal cell size the engine uses to turn image pixels into a cell span.
/// Renderers map it onto their real cell metrics.
pub const TERMINAL_CELL_WIDTH_PX: u32 = 10;
pub const TERMINAL_CELL_HEIGHT_PX: u32 = 20;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalScreenSnapshot {
    pub data: String,
    pub cols: usize,
    pub rows: usize,
    pub total_lines: usize,
    pub display_offset: usize,
    /// Rows at the top of the grid that are overscan context (content above
    /// the visible viewport, pre-rendered for smooth scrolling). 0 for
    /// plain viewport snapshots.
    #[serde(default)]
    pub margin_rows: usize,
    /// Rows at the bottom of the grid that are overscan context (content
    /// below the visible viewport, pre-rendered for smooth scrolling). 0
    /// for plain viewport snapshots.
    #[serde(default)]
    pub margin_rows_below: usize,
    pub scroll_pixel_offset: f64,
    pub application_cursor: bool,
    pub input_mode: TerminalInputMode,
    /// Window title set by the shell via OSC 0/2; None until one arrives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Per-viewport-row soft-wrap flags: true means the row continues onto the
    /// next without a hard line break, so copy joins them as one line. Empty
    /// when unknown (for example, when an older peer omits the metadata).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrapped_rows: Vec<bool>,
    /// OSC 133;A prompt-start lines in absolute buffer coordinates (0 =
    /// oldest retained scrollback line), sorted ascending.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prompt_marks: Vec<usize>,
    /// Inline images (iTerm2 OSC 1337 File) intersecting the viewport.
    /// Not serialized: the desktop renders in-process; remote viewers do
    /// not receive images yet.
    #[serde(skip)]
    pub images: Vec<TerminalScreenImage>,
    pub cells: Vec<TerminalScreenCellSnapshot>,
    pub cursor: TerminalScreenCursorSnapshot,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TerminalScreenCursorSnapshot {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
    pub shape: TerminalScreenCursorShape,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TerminalScreenCursorShape {
    #[default]
    Block,
    Beam,
    Underline,
    HollowBlock,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalScreenCellSnapshot {
    pub row: i32,
    pub col: usize,
    pub text: String,
    pub width: usize,
    pub fg: TerminalScreenColor,
    pub bg: TerminalScreenColor,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: TerminalScreenUnderline,
    /// SGR 58 underline color override; None means the text foreground.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline_color: Option<TerminalScreenColor>,
    /// OSC 8 hyperlink URI attached to this cell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    pub inverse: bool,
    pub hidden: bool,
    pub strikeout: bool,
}

/// Underline style carried per cell (SGR 4 and 4:x colon subparams).
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TerminalScreenUnderline {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TerminalScreenColor {
    Default,
    Named { name: String },
    Rgb { r: u8, g: u8, b: u8 },
    Indexed { index: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalQueryColors {
    pub foreground: (u8, u8, u8),
    pub background: (u8, u8, u8),
}

fn osc_color_payload((red, green, blue): (u8, u8, u8)) -> String {
    format!("rgb:{red:02x}{red:02x}/{green:02x}{green:02x}/{blue:02x}{blue:02x}")
}

/// An image laid over the cell grid. Equality ignores the pixel data (the id
/// is unique per stored image), keeping snapshot comparison cheap.
#[derive(Clone, Debug)]
pub struct TerminalScreenImage {
    pub id: u64,
    /// Viewport row of the top edge; negative when partly scrolled off.
    pub row: i32,
    pub col: usize,
    pub rows: usize,
    pub cols: usize,
    /// Encoded bytes (`Encoded`) or row-major pixels (`Rgba` / `Rgb`).
    pub data: Arc<Vec<u8>>,
    /// How `data` is encoded.
    pub format: TerminalImageFormat,
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// Source rectangle inside the image, in pixels (kitty `x` / `y` / `w` /
    /// `h`). The whole image for inline images without a crop.
    pub source_x: u32,
    pub source_y: u32,
    pub source_width: u32,
    pub source_height: u32,
    /// Pixel offset inside the anchor cell (kitty `X` / `Y`).
    pub offset_x: u32,
    pub offset_y: u32,
    /// Paint order; negative paints below the text.
    pub z_index: i32,
    /// How pixels map into the reserved cell box.
    pub fit: TerminalImageFit,
}

impl PartialEq for TerminalScreenImage {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.row == other.row
            && self.col == other.col
            && self.rows == other.rows
            && self.cols == other.cols
            && self.format == other.format
            && self.pixel_width == other.pixel_width
            && self.pixel_height == other.pixel_height
            && self.source_x == other.source_x
            && self.source_y == other.source_y
            && self.source_width == other.source_width
            && self.source_height == other.source_height
            && self.offset_x == other.offset_x
            && self.offset_y == other.offset_y
            && self.z_index == other.z_index
            && self.fit == other.fit
    }
}

/// Double-click selects a word (alacritty semantic search); triple-click a
/// whole logical line (following soft wraps).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalSelectionSpanKind {
    Word,
    Line,
}

/// A resolved selection span in absolute buffer coordinates (line 0 = oldest
/// scrollback), with an exclusive end column — ready to hand to the UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerminalSelectionSpan {
    pub start_line: i32,
    pub start_col: usize,
    pub end_line: i32,
    pub end_col: usize,
}

/// Requested or actual VT backend. Ghostty is experimental.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VtBackendKind {
    #[default]
    Alacritty,
    Ghostty,
}

impl VtBackendKind {
    /// Build capability, independent of the persisted backend preference.
    pub fn unavailable_reason(self) -> Option<&'static str> {
        match self {
            Self::Alacritty => None,
            Self::Ghostty => {
                #[cfg(feature = "ghostty-vt")]
                {
                    crate::ghostty_ffi::unavailable_reason()
                }
                #[cfg(not(feature = "ghostty-vt"))]
                {
                    Some("backend-unavailable")
                }
            }
        }
    }
}

pub struct HeadlessTerminalScreen {
    engine: TerminalScreenEngine,
    backend_kind: VtBackendKind,
    backend_fallback_reason: Option<String>,
    pending_scroll_pixels: f64,
}

pub struct HeadlessTerminalSnapshotRequest {
    rx: mpsc::Receiver<TerminalScreenSnapshot>,
}

impl HeadlessTerminalSnapshotRequest {
    pub fn snapshot(self) -> TerminalScreenSnapshot {
        self.rx.recv().unwrap_or_default()
    }
}

pub struct HeadlessTerminalBaselineRequest {
    rx: mpsc::Receiver<HeadlessTerminalBaselineSnapshot>,
}

/// Core-only metadata for the compact export, not a wire representation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalHistoryExport {
    pub data: String,
    /// The row window omitted rows from the active grid.
    pub line_limit_truncated: bool,
    /// The character budget prevented the prefix or a selected row from fitting.
    pub char_limit_truncated: bool,
}

/// History integrity and keyframe sampled in one screen-worker command.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeadlessTerminalBaselineSnapshot {
    /// Conservative, sticky proof of the primary grid's retained origin.
    /// This does not identify absolute rows or prove that a replay is complete.
    pub primary_origin_complete: bool,
    /// Only the opt-in desktop export has a retained grid generation.
    pub retained_generation: Option<u64>,
    /// None for alternate screens on the legacy raw replay path.
    pub history: Option<TerminalHistoryExport>,
    pub snapshot: TerminalScreenSnapshot,
}

impl HeadlessTerminalBaselineRequest {
    /// None preserves raw replay for alternate screens, whose primary grid is
    /// intentionally not exposed by the engine.
    pub fn snapshot(self) -> (Option<String>, TerminalScreenSnapshot) {
        let result = self.snapshot_with_integrity();
        (result.history.map(|history| history.data), result.snapshot)
    }

    /// Read the same baseline with core-local integrity metadata. A failed
    /// worker request has no origin proof and no compact export.
    pub fn snapshot_with_integrity(self) -> HeadlessTerminalBaselineSnapshot {
        self.rx.recv().unwrap_or_default()
    }
}

impl HeadlessTerminalScreen {
    pub fn new(cols: usize, rows: usize, scrollback: usize) -> Self {
        Self::new_with_responder(cols, rows, scrollback, None)
    }

    /// Like [`Self::new`], but installs a responder that receives the VT
    /// engine's query replies (DSR/CPR, DECRQM, DA, ...) for forwarding to
    /// the PTY.
    pub fn new_with_responder(
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
    ) -> Self {
        Self::new_with_backend(VtBackendKind::Alacritty, cols, rows, scrollback, responder)
    }

    /// Select a backend at construction, before any live or replayed output.
    /// An unavailable backend falls back without changing the caller's preference.
    pub fn new_with_backend(
        kind: VtBackendKind,
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
    ) -> Self {
        Self::new_with_backend_path(kind, cols, rows, scrollback, responder, None)
    }

    fn new_with_backend_path(
        kind: VtBackendKind,
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
        native_path: Option<std::path::PathBuf>,
    ) -> Self {
        let (engine, backend_kind, backend_fallback_reason) =
            TerminalScreenEngine::new(kind, cols, rows, scrollback, responder, native_path);
        Self {
            engine,
            backend_kind,
            backend_fallback_reason,
            pending_scroll_pixels: 0.0,
        }
    }

    #[cfg(all(test, feature = "ghostty-vt"))]
    fn new_with_backend_at(
        cols: usize, rows: usize, scrollback: usize, path: Option<std::path::PathBuf>,
    ) -> Self {
        Self::new_with_backend_path(VtBackendKind::Ghostty, cols, rows, scrollback, None, path)
    }

    /// The backend actually used by this screen, not the requested preference.
    pub fn backend_kind(&self) -> VtBackendKind {
        self.backend_kind
    }

    /// The construction-time fallback reason, if any.
    pub fn backend_fallback_reason(&self) -> Option<String> {
        self.backend_fallback_reason.clone()
    }

    pub fn set_event_sink(&mut self, sink: TerminalScreenEventSink) {
        self.engine.send(TerminalScreenCommand::SetEventSink(sink));
    }

    pub fn set_query_colors(&mut self, colors: Option<TerminalQueryColors>) {
        self.engine
            .send(TerminalScreenCommand::SetQueryColors(colors));
    }

    pub fn process(&mut self, bytes: &[u8]) {
        // Large writes are split so interleaved worker queries (snapshot,
        // display offset) wait for one chunk instead of one multi-second
        // parse. The VT parser is incremental; arbitrary split points are
        // safe.
        for chunk in bytes.chunks(PROCESS_CHUNK_BYTES) {
            self.engine.process(chunk);
        }
    }

    /// Process recorded output without answering the queries it contains.
    /// Replayed history can carry stale DSR/DA queries from a previous run;
    /// answering those would inject unsolicited reply bytes into the PTY.
    pub fn process_replay(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(PROCESS_CHUNK_BYTES) {
            if !chunk.is_empty() {
                self.engine
                    .send(TerminalScreenCommand::ProcessReplay(chunk.to_vec()));
            }
        }
    }

    /// Replace the active visible grid from an authoritative keyframe without
    /// moving the previous viewport into scrollback.
    pub fn replace_visible_with_keyframe(&mut self, bytes: &[u8]) {
        self.pending_scroll_pixels = 0.0;
        self.engine
            .send(TerminalScreenCommand::ReplaceVisible(bytes.to_vec()));
    }

    pub(crate) fn restore_visible_wrapped_rows(&mut self, wrapped_rows: &[bool]) {
        self.engine.send(TerminalScreenCommand::RestoreWrappedRows(
            wrapped_rows.to_vec(),
        ));
    }

    /// Rebuild recorded history and replace only its visible grid with the
    /// matching authority keyframe. The caller holds the screen transaction lock.
    pub fn rebuild_from_baseline(
        &mut self,
        history: &[u8],
        keyframe: &[u8],
        wrapped_rows: &[bool],
    ) {
        self.rebuild_with_primary_anchor(history, keyframe, wrapped_rows, 0);
    }

    pub fn rebuild_with_primary_anchor(
        &mut self,
        history: &[u8],
        keyframe: &[u8],
        wrapped_rows: &[bool],
        primary_offset: usize,
    ) {
        self.clear();
        self.process_replay(history);
        if primary_offset != 0 && keyframe.starts_with(b"\x1b[?1049h") {
            self.scroll_to_offset(primary_offset);
        }
        if !keyframe.is_empty() {
            self.replace_visible_with_keyframe(keyframe);
            self.restore_visible_wrapped_rows(wrapped_rows);
        }
        self.scroll_to_bottom();
    }

    pub fn replace_with_keyframe(&mut self, bytes: &[u8]) {
        self.clear();
        // Keyframes are recorded output; never answer the queries they
        // contain.
        self.engine.send(TerminalScreenCommand::ProcessKeyframe(bytes.to_vec()));
        self.process_replay(b"\x1b[3J");
        self.scroll_to_bottom();
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.pending_scroll_pixels = 0.0;
        self.engine.resize(cols, rows);
    }

    pub fn set_scrollback(&mut self, scrollback: usize) {
        self.engine.set_scrollback(scrollback);
    }

    pub fn scroll_lines(&mut self, lines: i32) {
        if lines == 0 {
            return;
        }
        self.pending_scroll_pixels = 0.0;
        self.engine.scroll_lines(lines);
    }

    pub fn scroll_pixels(&mut self, pixels: f64, cell_height: f64) {
        if !pixels.is_finite() || pixels == 0.0 || !cell_height.is_finite() || cell_height <= 0.0 {
            return;
        }
        self.pending_scroll_pixels += pixels;
        let requested_lines = (self.pending_scroll_pixels / cell_height).trunc() as i32;
        if requested_lines != 0 {
            let previous_offset = self.engine.display_offset() as i32;
            self.engine.scroll_lines(requested_lines);
            let applied_lines = self.engine.display_offset() as i32 - previous_offset;
            self.pending_scroll_pixels -= applied_lines as f64 * cell_height;
            if applied_lines != requested_lines
                && ((requested_lines > 0 && self.pending_scroll_pixels > 0.0)
                    || (requested_lines < 0 && self.pending_scroll_pixels < 0.0))
            {
                self.pending_scroll_pixels = 0.0;
            }
        }
        if self.engine.display_offset() == 0 && self.pending_scroll_pixels < 0.0 {
            self.pending_scroll_pixels = 0.0;
        }
        if self.pending_scroll_pixels > 0.0 && !self.engine.has_history_above_viewport() {
            self.pending_scroll_pixels = 0.0;
        }
    }

    pub fn settle_pixel_scroll(&mut self) {
        // Pixel scrolling intentionally allows the viewport to stop between
        // terminal rows. Snapping here makes every drag look like a row-based
        // rebound; true bounds are already clamped in `scroll_pixels`.
    }

    pub fn scroll_to_bottom(&mut self) {
        self.pending_scroll_pixels = 0.0;
        self.engine.scroll_to_bottom();
    }

    /// Scroll the viewport to an absolute history offset (0 = bottom).
    /// The delta is computed on the worker against the live engine offset,
    /// so callers never compound errors from a lagging published offset.
    pub fn scroll_to_offset(&mut self, offset: usize) {
        self.pending_scroll_pixels = 0.0;
        self.engine.scroll_to_offset(offset);
    }

    /// Current input mode read from the live engine (blocking worker
    /// round-trip). Use for decisions that must not act on a stale
    /// published snapshot, e.g. bracketed paste.
    pub fn input_mode(&self) -> TerminalInputMode {
        self.engine.input_mode()
    }

    /// Request a snapshot of the viewport as it would appear at `offset`,
    /// without disturbing the current scroll position. Used to pre-render
    /// overscan context for remote scrolling.
    pub fn snapshot_at_offset_request(&self, offset: usize) -> HeadlessTerminalSnapshotRequest {
        let (tx, rx) = mpsc::channel();
        let _ = self
            .engine
            .tx
            .send(TerminalScreenCommand::SnapshotAtOffset { offset, reply: tx });
        HeadlessTerminalSnapshotRequest { rx }
    }

    /// Retained primary history in absolute row order, including soft wraps
    /// and the primary reading offset even when the alternate grid is active.
    pub fn primary_history(&self) -> Option<(usize, Vec<(String, bool)>)> {
        self.engine.request(TerminalScreenCommand::PrimaryHistory)
    }

    pub fn display_offset(&self) -> usize {
        self.engine.display_offset()
    }

    pub(crate) fn selection_epoch(&self) -> u64 {
        self.engine.request(TerminalScreenCommand::SelectionEpoch)
    }

    pub fn clear(&mut self) {
        self.engine.clear();
        self.pending_scroll_pixels = 0.0;
    }

    /// Drop scrollback and screen but keep the cursor row as the new top line,
    /// so the shell prompt survives (iTerm/Zed-style clear).
    pub fn clear_keep_prompt(&mut self) {
        self.engine.clear_keep_prompt();
        self.pending_scroll_pixels = 0.0;
    }

    pub fn snapshot(&self) -> TerminalScreenSnapshot {
        self.engine.snapshot(self.pending_scroll_pixels)
    }

    /// Resolve the word/line selection span around a buffer cell. Blocks on the
    /// screen worker (a rare click action), like [`Self::display_offset`].
    pub fn selection_span(
        &self,
        line: i32,
        col: usize,
        kind: TerminalSelectionSpanKind,
    ) -> Option<TerminalSelectionSpan> {
        self.engine.selection_span(line, col, kind)
    }

    /// Request an asynchronous snapshot. `include_data` controls whether the
    /// ANSI repaint string (`TerminalScreenSnapshot::data`) is generated;
    /// consumers that only read `cells` should pass `false` to skip that
    /// work on the screen worker.
    pub fn snapshot_request(&self, include_data: bool) -> HeadlessTerminalSnapshotRequest {
        self.engine
            .snapshot_request(self.pending_scroll_pixels, include_data)
    }

    /// Atomically export compact parsed history and the current visible screen.
    /// Raw repaint traffic never consumes this history budget. The host's
    /// cursor, display offset and terminal modes are unchanged.
    pub fn baseline_snapshot_request(
        &self,
        max_chars: usize,
        max_lines: usize,
        viewport_max_lines: Option<usize>,
    ) -> HeadlessTerminalBaselineRequest {
        self.request_grid_snapshot(max_chars, max_lines, viewport_max_lines, false)
    }

    /// Snapshot the retained primary grid and the active keyframe together.
    /// The generation is independent of selection changes and buffer switches.
    pub fn paired_baseline_request(
        &self,
        max_chars: usize,
        max_lines: usize,
    ) -> HeadlessTerminalBaselineRequest {
        self.request_grid_snapshot(max_chars, max_lines, None, true)
    }

    fn request_grid_snapshot(
        &self,
        max_chars: usize,
        max_lines: usize,
        viewport_max_lines: Option<usize>,
        paired: bool,
    ) -> HeadlessTerminalBaselineRequest {
        let (tx, rx) = mpsc::channel();
        self.engine.send(TerminalScreenCommand::BaselineSnapshot {
            paired,
            max_chars,
            max_lines,
            viewport_max_lines,
            reply: tx,
        });
        HeadlessTerminalBaselineRequest { rx }
    }

    /// Build a read-only viewport snapshot for a remote observer. The
    /// requested offset and reported total are clamped to the trailing
    /// `max_lines` window so mobile scrollback cannot expose an unbounded
    /// virtual range, and the live terminal viewport is restored before the
    /// command completes.
    pub fn remote_viewport_snapshot_request(
        &self,
        display_offset: usize,
        overscan_rows: usize,
        max_lines: usize,
    ) -> HeadlessTerminalSnapshotRequest {
        self.engine
            .remote_viewport_snapshot_request(display_offset, overscan_rows, max_lines)
    }
}

#[derive(Clone)]
struct TerminalScreenEngine {
    tx: mpsc::Sender<TerminalScreenCommand>,
}

impl TerminalScreenEngine {
    fn new(
        kind: VtBackendKind,
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
        native_path: Option<std::path::PathBuf>,
    ) -> (Self, VtBackendKind, Option<String>) {
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel(0);
        thread::Builder::new()
            .name("codux-terminal-screen".to_string())
            .spawn(move || {
                let mut reason = None;
                let mut actual = VtBackendKind::Alacritty;
                let engine: Box<dyn VtEngine> = if kind == VtBackendKind::Ghostty {
                    #[cfg(feature = "ghostty-vt")]
                    {
                        match ghostty_engine::GhosttyEngine::new(
                            cols, rows, scrollback, responder.clone(), native_path.as_deref(),
                        ) {
                            Ok(engine) => {
                                actual = VtBackendKind::Ghostty;
                                Box::new(engine)
                            }
                            Err(err) => {
                                reason = Some(crate::ghostty_ffi::fallback_reason(Err(err)).to_owned());
                                Box::new(AlacrittyEngine::new(cols, rows, scrollback, responder))
                            }
                        }
                    }
                    #[cfg(not(feature = "ghostty-vt"))]
                    {
                        let _ = (native_path, &mut actual);
                        reason = Some("backend-unavailable".to_owned());
                        Box::new(AlacrittyEngine::new(cols, rows, scrollback, responder))
                    }
                } else {
                    Box::new(AlacrittyEngine::new(cols, rows, scrollback, responder))
                };
                // All native handles remain on the worker; publish only the creation result.
                if ready_tx.send((actual, reason)).is_ok() {
                    TerminalScreenWorker::new(engine).run(rx);
                }
            })
            .expect("failed to spawn terminal screen worker");
        let (actual, reason) = ready_rx.recv().expect("terminal screen worker initialization failed");
        (Self { tx }, actual, reason)
    }

    fn clear(&mut self) {
        self.send(TerminalScreenCommand::Clear);
    }

    fn clear_keep_prompt(&mut self) {
        self.send(TerminalScreenCommand::ClearKeepPrompt);
    }

    fn send(&self, command: TerminalScreenCommand) {
        let _ = self.tx.send(command);
    }

    fn request<R: Default>(
        &self,
        build: impl FnOnce(mpsc::Sender<R>) -> TerminalScreenCommand,
    ) -> R {
        let (tx, rx) = mpsc::channel();
        if self.tx.send(build(tx)).is_err() {
            return R::default();
        }
        rx.recv().unwrap_or_default()
    }

    fn process(&mut self, bytes: &[u8]) {
        if !bytes.is_empty() {
            self.send(TerminalScreenCommand::Process(bytes.to_vec()));
        }
    }

    fn resize(&mut self, cols: usize, rows: usize) {
        self.send(TerminalScreenCommand::Resize { cols, rows });
    }

    fn set_scrollback(&mut self, scrollback: usize) {
        self.send(TerminalScreenCommand::SetScrollback(scrollback));
    }

    fn scroll_lines(&mut self, lines: i32) {
        if lines != 0 {
            self.send(TerminalScreenCommand::ScrollLines(lines));
        }
    }

    fn scroll_to_bottom(&mut self) {
        self.send(TerminalScreenCommand::ScrollToBottom);
    }

    fn scroll_to_offset(&mut self, offset: usize) {
        self.send(TerminalScreenCommand::ScrollToOffset(offset));
    }

    fn display_offset(&self) -> usize {
        self.request(TerminalScreenCommand::DisplayOffset)
    }

    fn input_mode(&self) -> TerminalInputMode {
        self.request(TerminalScreenCommand::InputMode)
    }

    fn selection_span(
        &self,
        line: i32,
        col: usize,
        kind: TerminalSelectionSpanKind,
    ) -> Option<TerminalSelectionSpan> {
        self.request(|reply| TerminalScreenCommand::SelectionSpan {
            line,
            col,
            kind,
            reply,
        })
    }

    fn snapshot(&self, scroll_pixel_offset: f64) -> TerminalScreenSnapshot {
        self.request(|reply| TerminalScreenCommand::Snapshot {
            scroll_pixel_offset,
            include_data: true,
            reply,
        })
    }

    fn snapshot_request(
        &self,
        scroll_pixel_offset: f64,
        include_data: bool,
    ) -> HeadlessTerminalSnapshotRequest {
        let (tx, rx) = mpsc::channel();
        let _ = self.tx.send(TerminalScreenCommand::Snapshot {
            scroll_pixel_offset,
            include_data,
            reply: tx,
        });
        HeadlessTerminalSnapshotRequest { rx }
    }

    fn remote_viewport_snapshot_request(
        &self,
        display_offset: usize,
        overscan_rows: usize,
        max_lines: usize,
    ) -> HeadlessTerminalSnapshotRequest {
        let (tx, rx) = mpsc::channel();
        let _ = self.tx.send(TerminalScreenCommand::RemoteViewportSnapshot {
            display_offset,
            overscan_rows,
            max_lines,
            reply: tx,
        });
        HeadlessTerminalSnapshotRequest { rx }
    }

    fn has_history_above_viewport(&self) -> bool {
        self.request(TerminalScreenCommand::HasHistoryAboveViewport)
    }
}

enum TerminalScreenCommand {
    Process(Vec<u8>),
    ProcessReplay(Vec<u8>),
    ProcessKeyframe(Vec<u8>),
    ReplaceVisible(Vec<u8>),
    RestoreWrappedRows(Vec<bool>),
    SetEventSink(TerminalScreenEventSink),
    SetQueryColors(Option<TerminalQueryColors>),
    Resize {
        cols: usize,
        rows: usize,
    },
    ScrollLines(i32),
    SetScrollback(usize),
    ScrollToBottom,
    ScrollToOffset(usize),
    DisplayOffset(mpsc::Sender<usize>),
    SelectionEpoch(mpsc::Sender<u64>),
    PrimaryHistory(mpsc::Sender<Option<(usize, Vec<(String, bool)>)>>),
    InputMode(mpsc::Sender<TerminalInputMode>),
    HasHistoryAboveViewport(mpsc::Sender<bool>),
    Snapshot {
        scroll_pixel_offset: f64,
        include_data: bool,
        reply: mpsc::Sender<TerminalScreenSnapshot>,
    },
    BaselineSnapshot {
        paired: bool,
        max_chars: usize,
        max_lines: usize,
        viewport_max_lines: Option<usize>,
        reply: mpsc::Sender<HeadlessTerminalBaselineSnapshot>,
    },
    // Atomic peek at another history offset: scrolls, snapshots, restores.
    // Atomicity inside one command keeps concurrent snapshot consumers from
    // observing the temporary position.
    SnapshotAtOffset {
        offset: usize,
        reply: mpsc::Sender<TerminalScreenSnapshot>,
    },
    RemoteViewportSnapshot {
        display_offset: usize,
        overscan_rows: usize,
        max_lines: usize,
        reply: mpsc::Sender<TerminalScreenSnapshot>,
    },
    SelectionSpan {
        line: i32,
        col: usize,
        kind: TerminalSelectionSpanKind,
        reply: mpsc::Sender<Option<TerminalSelectionSpan>>,
    },
    Clear,
    ClearKeepPrompt,
}

/// Fixed grid size handed to the alacritty `Term`; scrollback is configured
/// separately via [`AlacrittyConfig::scrolling_history`].
struct HeadlessTermSize {
    cols: usize,
    rows: usize,
}

impl HeadlessTermSize {
    fn new(cols: usize, rows: usize) -> Self {
        Self { cols, rows }
    }
}

impl Dimensions for HeadlessTermSize {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

/// Buffers the VT engine's query replies (DSR/CPR, DECRQM, DA, ...) emitted
/// while parsing. They are drained to the PTY responder after each parse
/// completes; `Rc`/`RefCell` are sound because the worker (and the engine it
/// owns) live entirely on the dedicated worker thread.
#[derive(Clone)]
struct HeadlessEventProxy {
    events: Rc<RefCell<Vec<Event>>>,
}

impl EventListener for HeadlessEventProxy {
    fn send_event(&self, event: Event) {
        self.events.borrow_mut().push(event);
    }
}

/// Operations used by the screen worker. The engine never crosses its thread boundary.
trait VtEngine {
    fn advance(&mut self, bytes: &[u8]);
    /// Apply the bytes the parser is holding back for a synchronized update
    /// (`ESC [ ? 2026 h` ... `ESC [ ? 2026 l`) and keep buffering the rest of
    /// the frame. A parser in synchronized mode does not touch the grid, so
    /// the cursor an intercepted sequence samples would otherwise still be
    /// the previous frame's cursor. Engines that apply synchronized bytes as
    /// they arrive have nothing to do.
    fn flush_synchronized_update(&mut self) {}
    fn prepare_keyframe(&self, _bytes: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn finish_feed(&mut self, answer_queries: bool);
    fn set_event_sink(&mut self, sink: TerminalScreenEventSink);
    fn set_query_colors(&mut self, colors: Option<TerminalQueryColors>);
    fn set_alternate_screen(&mut self, alternate: bool);
    fn reset_visible_grid(&mut self);
    fn restore_visible_wrapped_rows(&mut self, wrapped_rows: &[bool]);
    fn size(&self) -> (usize, usize);
    fn cursor_buffer_position(&self) -> (i32, usize);
    fn resize(&mut self, cols: usize, rows: usize);
    fn set_scrollback(&mut self, scrollback: usize);
    fn scroll_lines(&mut self, lines: i32);
    fn scroll_to_bottom(&mut self);
    fn scroll_to_offset(&mut self, offset: usize);
    fn display_offset(&self) -> usize;
    fn input_mode(&self) -> TerminalInputMode;
    fn has_history_above_viewport(&self) -> bool;
    fn total_lines(&self) -> usize;
    fn primary_history(&self) -> Option<(usize, Vec<(String, bool)>)>;
    fn primary_origin_complete(&self) -> bool;
    fn retained_primary(
        &self,
        _max_chars: usize,
        _max_lines: usize,
    ) -> Option<(u64, TerminalHistoryExport)> {
        None
    }
    fn selection_epoch(&self) -> u64;
    fn parsed_history_export(&self, max_chars: usize, max_lines: usize) -> TerminalHistoryExport;
    fn selection_span(
        &self,
        line: i32,
        col: usize,
        kind: TerminalSelectionSpanKind,
    ) -> Option<TerminalSelectionSpan>;
    fn snapshot(&mut self, scroll_pixel_offset: f64, include_data: bool) -> TerminalScreenSnapshot;
    fn clear(&mut self);
    fn clear_keep_prompt(&mut self);
}

struct AlacrittyEngine {
    term: Term<HeadlessEventProxy>,
    hidden_primary: Option<Grid<Cell>>,
    primary_origin_complete: bool,
    retained_generation: Option<u64>,
    selection_epoch: u64,
    config: AlacrittyConfig,
    parser: Processor,
    events: Rc<RefCell<Vec<Event>>>,
    cols: usize,
    rows: usize,
    scrollback: usize,
    responder: Option<TerminalPtyResponder>,
    event_sink: Option<TerminalScreenEventSink>,
    title: Option<String>,
}

struct TerminalScreenWorker {
    engine: Box<dyn VtEngine>,
    /// OSC 133;A prompt-start lines (absolute buffer coordinates at record
    /// time); exact until the scrollback cap starts dropping lines.
    prompt_marks: Vec<usize>,
    /// Chunk-boundary carry: bytes held back because they may be the start
    /// of a split intercepted sequence (prompt mark or inline image).
    prompt_mark_carry: Vec<u8>,
    /// Stored inline images anchored to absolute buffer lines.
    images: Vec<StoredInlineImage>,
    /// In-flight OSC 1337 capture spanning feed chunks.
    image_capture: Option<TerminalImageCapture>,
    next_image_id: u64,
    /// Kitty graphics images and placements (engine-agnostic subset).
    kitty: KittyGraphics,
}

struct StoredInlineImage {
    id: u64,
    line: usize,
    col: usize,
    rows: usize,
    cols: usize,
    alt_screen: bool,
    pixel_width: u32,
    pixel_height: u32,
    data: Arc<Vec<u8>>,
}

struct TerminalImageCapture {
    buffer: Vec<u8>,
    overflowed: bool,
}

impl AlacrittyEngine {
    fn new(
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
    ) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let events = Rc::new(RefCell::new(Vec::new()));
        let config = AlacrittyConfig {
            scrolling_history: scrollback,
            // The engine then answers `CSI ? u` queries and tracks the kitty
            // keyboard flag stack; the key encoder reads the flags back via
            // TerminalInputMode::kitty_flags.
            kitty_keyboard: true,
            ..Default::default()
        };
        let term = Term::new(
            config.clone(),
            &HeadlessTermSize::new(cols, rows),
            HeadlessEventProxy {
                events: events.clone(),
            },
        );
        Self {
            term,
            hidden_primary: None,
            primary_origin_complete: true,
            retained_generation: Some(1),
            selection_epoch: next_selection_epoch(),
            config,
            parser: Processor::new(),
            events,
            cols,
            rows,
            scrollback,
            responder,
            event_sink: None,
            title: None,
        }
    }

    fn window_size(&self) -> WindowSize {
        WindowSize {
            num_lines: self.rows.try_into().unwrap_or(u16::MAX),
            num_cols: self.cols.try_into().unwrap_or(u16::MAX),
            cell_width: TERMINAL_CELL_WIDTH_PX as u16,
            cell_height: TERMINAL_CELL_HEIGHT_PX as u16,
        }
    }
}

// Alacritty exposes only its active grid. Observe the actual parser dispatch
// at the primary-to-alternate transition, not byte-pattern guesses or a
// temporary screen swap. The retained copy follows inactive-grid resizes.
mod primary_observer {
    use super::*;
    use alacritty_terminal::vte::ansi::{self, *};

    pub(super) struct HandlerObserver<'a> {
        pub term: &'a mut Term<HeadlessEventProxy>,
        pub hidden: &'a mut Option<Grid<Cell>>,
        pub primary_origin_complete: &'a mut bool,
        pub retained_generation: &'a mut Option<u64>,
        pub selection_epoch: &'a mut u64,
        pub scrollback: usize,
    }

    impl HandlerObserver<'_> {
        // A single dispatch may rotate multiple rows, including when the
        // history was not yet full. At capacity, row count alone cannot
        // distinguish exact fill from eviction.
        fn observe_possible_scroll(&mut self) {
            if !self.term.mode().contains(TermMode::ALT_SCREEN)
                && self.term.grid().history_size() >= self.scrollback
            {
                *self.primary_origin_complete = false;
                // Each possible eviction starts a different coordinate
                // space. A fresh pane can establish a new origin after the
                // idle retention window expands, never extend an old one.
                *self.retained_generation = self.retained_generation.and_then(|g| g.checked_add(1));
                // At capacity, the count cannot establish which rows survived.
                *self.selection_epoch = next_selection_epoch();
            }
        }
    }

    pub(super) fn capture(term: &Term<HeadlessEventProxy>) -> Grid<Cell> {
        let mut grid = term.grid().clone();
        grid.saved_cursor = grid.cursor.clone();
        grid
    }

    macro_rules! forward {
        ($( $name:ident($($arg:ident: $ty:ty),*); )*) => {
            $(fn $name(&mut self, $($arg: $ty),*) {
                Handler::$name(self.term, $($arg),*);
            })*
        };
    }

    macro_rules! observe_scroll {
        ($( $name:ident($($arg:ident: $ty:ty),*); )*) => {
            $(fn $name(&mut self, $($arg: $ty),*) {
                Handler::$name(self.term, $($arg),*);
                self.observe_possible_scroll();
            })*
        };
    }

    impl Handler for HandlerObserver<'_> {
        fn set_private_mode(&mut self, mode: PrivateMode) {
            if mode == NamedPrivateMode::SwapScreenAndSetRestoreCursor.into()
                && !self.term.mode().contains(TermMode::ALT_SCREEN)
            {
                *self.hidden = Some(capture(self.term));
                *self.selection_epoch = next_selection_epoch();
            }
            self.term.set_private_mode(mode);
        }

        fn unset_private_mode(&mut self, mode: PrivateMode) {
            if mode == NamedPrivateMode::SwapScreenAndSetRestoreCursor.into()
                && self.term.mode().contains(TermMode::ALT_SCREEN)
            {
                *self.selection_epoch = next_selection_epoch();
            }
            self.term.unset_private_mode(mode);
            if !self.term.mode().contains(TermMode::ALT_SCREEN) {
                *self.hidden = None;
            }
        }

        fn reset_state(&mut self) {
            *self.primary_origin_complete = false;
            *self.retained_generation = None;
            *self.selection_epoch = next_selection_epoch();
            self.term.reset_state();
            *self.hidden = None;
        }

        fn clear_screen(&mut self, mode: ansi::ClearMode) {
            let clears_saved = matches!(mode, ansi::ClearMode::Saved);
            let clears_viewport = matches!(mode, ansi::ClearMode::All);
            if clears_saved && !self.term.mode().contains(TermMode::ALT_SCREEN) {
                *self.primary_origin_complete = false;
                *self.retained_generation = None;
                *self.selection_epoch = next_selection_epoch();
            }
            Handler::clear_screen(self.term, mode);
            if clears_viewport {
                self.observe_possible_scroll();
            }
        }

        observe_scroll! {
            input(c: char);
            put_tab(count: u16);
            linefeed();
            newline();
            scroll_up(lines: usize);
            delete_lines(lines: usize);
        }

        forward! {
            decaln();
            goto(line: i32, col: usize);
            goto_line(line: i32);
            goto_col(col: usize);
            insert_blank(count: usize);
            move_up(lines: usize);
            move_down(lines: usize);
            move_forward(cols: usize);
            move_backward(cols: usize);
            identify_terminal(intermediate: Option<char>);
            report_keyboard_mode();
            push_keyboard_mode(mode: KeyboardModes);
            pop_keyboard_modes(to_pop: u16);
            set_keyboard_mode(mode: KeyboardModes, apply: KeyboardModesApplyBehavior);
            device_status(arg: usize);
            move_down_and_cr(lines: usize);
            move_up_and_cr(lines: usize);
            backspace();
            carriage_return();
            bell();
            substitute();
            set_horizontal_tabstop();
            scroll_down(lines: usize);
            insert_blank_lines(lines: usize);
            erase_chars(count: usize);
            delete_chars(count: usize);
            move_backward_tabs(count: u16);
            move_forward_tabs(count: u16);
            save_cursor_position();
            restore_cursor_position();
            clear_line(mode: ansi::LineClearMode);
            set_color(index: usize, color: Rgb);
            dynamic_color_sequence(prefix: String, index: usize, terminator: &str);
            reset_color(index: usize);
            clipboard_store(clipboard: u8, base64: &[u8]);
            clipboard_load(clipboard: u8, terminator: &str);
            clear_tabs(mode: ansi::TabulationClearMode);
            reverse_index();
            set_hyperlink(hyperlink: Option<Hyperlink>);
            terminal_attribute(attr: Attr);
            report_private_mode(mode: PrivateMode);
            set_mode(mode: ansi::Mode);
            unset_mode(mode: ansi::Mode);
            report_mode(mode: ansi::Mode);
            set_scrolling_region(top: usize, bottom: Option<usize>);
            set_keypad_application_mode();
            unset_keypad_application_mode();
            configure_charset(index: CharsetIndex, charset: StandardCharset);
            set_active_charset(index: CharsetIndex);
            set_cursor_style(style: Option<CursorStyle>);
            set_cursor_shape(shape: CursorShape);
            set_title(title: Option<String>);
            push_title();
            pop_title();
            text_area_size_pixels();
            text_area_size_chars();
        }
    }
}

/// Begins a synchronized update; the parser buffers until the matching
/// `ESC [ ? 2026 l`.
const SYNC_UPDATE_BEGIN: &[u8] = b"\x1b[?2026h";

fn compact_grid_export(
    grid: &Grid<Cell>,
    max_chars: usize,
    max_lines: usize,
) -> TerminalHistoryExport {
    const PREFIX: &str = "\x1b[?1049l\x1b[0m\x1b[H";
    let mut char_limit_truncated = max_chars < PREFIX.len();
    if char_limit_truncated || max_lines == 0 {
        return TerminalHistoryExport {
            data: String::new(),
            line_limit_truncated: max_lines < grid.total_lines(),
            char_limit_truncated,
        };
    }
    let first = grid
        .topmost_line()
        .0
        .max(grid.screen_lines() as i32 - max_lines as i32);
    let line_limit_truncated = first > grid.topmost_line().0;
    let mut retained = Vec::new();
    let mut chars = PREFIX.len();
    // Keep whole encoded rows, each with independent style/link state, so
    // the budget never cuts a UTF-8 character or an ANSI/OSC sequence.
    for row in (first..grid.screen_lines() as i32).rev() {
        let line = Line(row);
        let cells = &grid[line];
        let wrapped = cells[Column(grid.columns() - 1)]
            .flags
            .contains(Flags::WRAPLINE);
        let mut encoded = history_row_data(grid.columns(), |col| &cells[Column(col)], wrapped);
        if row + 1 < grid.screen_lines() as i32 && !wrapped {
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
    let mut data = String::with_capacity(chars);
    data.push_str(PREFIX);
    for row in retained.iter().rev() {
        data.push_str(row);
    }
    TerminalHistoryExport {
        data,
        line_limit_truncated,
        char_limit_truncated,
    }
}

impl VtEngine for AlacrittyEngine {
    fn flush_synchronized_update(&mut self) {
        // Nothing buffered means nothing to apply, and re-arming would start a
        // frame the program never asked for.
        if self.parser.sync_bytes_count() == 0 {
            return;
        }
        let mut observer = primary_observer::HandlerObserver {
            term: &mut self.term,
            hidden: &mut self.hidden_primary,
            primary_origin_complete: &mut self.primary_origin_complete,
            retained_generation: &mut self.retained_generation,
            selection_epoch: &mut self.selection_epoch,
            scrollback: self.scrollback,
        };
        self.parser.stop_sync(&mut observer);
        // The program is still inside its frame: resume buffering so a
        // snapshot cannot catch the rest of the frame half-painted.
        self.parser.advance(&mut observer, SYNC_UPDATE_BEGIN);
    }

    fn advance(&mut self, bytes: &[u8]) {
        self.parser.advance(
            &mut primary_observer::HandlerObserver {
                term: &mut self.term,
                hidden: &mut self.hidden_primary,
                primary_origin_complete: &mut self.primary_origin_complete,
                retained_generation: &mut self.retained_generation,
                selection_epoch: &mut self.selection_epoch,
                scrollback: self.scrollback,
            },
            bytes,
        );
    }

    fn finish_feed(&mut self, answer_queries: bool) {
        let events: Vec<Event> = self.events.borrow_mut().drain(..).collect();
        // Titles apply for replayed history too: restored output re-sets the
        // title the shell had established before the restore.
        for event in &events {
            match event {
                Event::Title(title) => self.title = Some(title.clone()),
                Event::ResetTitle => self.title = None,
                _ => {}
            }
        }
        if !answer_queries {
            return;
        }
        for event in events {
            match event {
                Event::PtyWrite(text) => {
                    if let Some(responder) = self.responder.as_ref() {
                        responder(text.as_bytes());
                    }
                }
                Event::TextAreaSizeRequest(format) => {
                    if let Some(responder) = self.responder.as_ref() {
                        responder(format(self.window_size()).as_bytes());
                    }
                }
                Event::ColorRequest(index, format) => {
                    if index < alacritty_terminal::term::color::COUNT
                        && let (Some(responder), Some(color)) =
                            (self.responder.as_ref(), self.term.colors()[index])
                    {
                        responder(format(color).as_bytes());
                    }
                }
                // OSC 52 write; loads are ignored (remote clipboard reads are
                // a data leak, matching most terminals' default).
                Event::ClipboardStore(_, text) => {
                    if let Some(sink) = self.event_sink.as_ref() {
                        sink(TerminalScreenEvent::ClipboardStore(text));
                    }
                }
                Event::Bell => {
                    if let Some(sink) = self.event_sink.as_ref() {
                        sink(TerminalScreenEvent::Bell);
                    }
                }
                _ => {}
            }
        }
    }

    fn set_event_sink(&mut self, sink: TerminalScreenEventSink) {
        self.event_sink = Some(sink);
    }

    fn set_alternate_screen(&mut self, alternate: bool) {
        if self.term.mode().contains(TermMode::ALT_SCREEN) != alternate {
            self.selection_epoch = next_selection_epoch();
            if alternate {
                self.hidden_primary = Some(primary_observer::capture(&self.term));
            } else {
                self.hidden_primary = None;
            }
            self.term.swap_alt();
        }
    }

    fn reset_visible_grid(&mut self) {
        self.term.grid_mut().reset_region(..);
    }

    fn size(&self) -> (usize, usize) {
        (self.term.columns(), self.term.screen_lines())
    }

    fn cursor_buffer_position(&self) -> (i32, usize) {
        let grid = self.term.grid();
        (
            grid.cursor.point.line.0 + grid.history_size() as i32,
            grid.cursor.point.column.0,
        )
    }

    fn scroll_to_bottom(&mut self) {
        self.term.scroll_display(Scroll::Bottom);
    }

    fn input_mode(&self) -> TerminalInputMode {
        terminal_input_mode(&self.term)
    }

    fn clear(&mut self) {
        let event_sink = self.event_sink.take();
        let query_colors = match (
            self.term.colors()[NamedColor::Foreground],
            self.term.colors()[NamedColor::Background],
        ) {
            (Some(foreground), Some(background)) => Some(TerminalQueryColors {
                foreground: (foreground.r, foreground.g, foreground.b),
                background: (background.r, background.g, background.b),
            }),
            _ => None,
        };
        *self = Self::new(
            self.cols,
            self.rows,
            self.scrollback,
            self.responder.clone(),
        );
        self.primary_origin_complete = false;
        self.retained_generation = None;
        self.event_sink = event_sink;
        self.set_query_colors(query_colors);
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
        self.advance(sequence.as_bytes());
    }

    fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if self.cols == cols && self.rows == rows {
            return;
        }
        // Neither primary nor hidden-primary reflow exposes a row mapping.
        self.primary_origin_complete = false;
        // Reflow cannot extend a previous history proof. It starts a new
        // coordinate space for a fresh viewer only. Never restore a lost origin.
        self.retained_generation = self
            .retained_generation
            .and_then(|epoch| epoch.checked_add(1));
        self.selection_epoch = next_selection_epoch();
        self.cols = cols;
        self.rows = rows;
        self.term.resize(HeadlessTermSize::new(cols, rows));
        if let Some(grid) = self.hidden_primary.as_mut() {
            grid.resize(true, rows, cols);
        }
    }

    fn restore_visible_wrapped_rows(&mut self, wrapped_rows: &[bool]) {
        let cols = self.term.columns();
        let rows = self.term.screen_lines();
        if cols == 0 || rows == 0 {
            return;
        }
        let display_offset = self.term.grid().display_offset() as i32;
        let topmost = self.term.grid().topmost_line();
        let bottommost = self.term.grid().bottommost_line();
        let grid = self.term.grid_mut();
        for row in 0..rows {
            let line = Line(row as i32 - display_offset);
            if line < topmost || line > bottommost {
                continue;
            }
            grid[line][Column(cols - 1)].flags.set(
                Flags::WRAPLINE,
                wrapped_rows.get(row).copied().unwrap_or(false),
            );
        }
    }

    fn set_scrollback(&mut self, scrollback: usize) {
        if self.scrollback == scrollback {
            return;
        }
        let primary = if self.term.mode().contains(TermMode::ALT_SCREEN) {
            self.hidden_primary.as_ref()
        } else {
            Some(self.term.grid())
        };
        if primary.is_none_or(|grid| grid.history_size() > scrollback) {
            self.primary_origin_complete = false;
            self.retained_generation = self.retained_generation.and_then(|g| g.checked_add(1));
            self.selection_epoch = next_selection_epoch();
        }
        self.scrollback = scrollback;
        self.config.scrolling_history = scrollback;
        self.term.set_options(self.config.clone());
        if let Some(grid) = self.hidden_primary.as_mut() {
            grid.update_history(scrollback);
        }
    }

    fn scroll_lines(&mut self, lines: i32) {
        if lines == 0 {
            return;
        }
        // Positive `lines` scrolls up into history; `Scroll::Delta` uses the
        // same sign (it adds to the display offset).
        self.term.scroll_display(Scroll::Delta(lines));
    }

    fn scroll_to_offset(&mut self, offset: usize) {
        let delta = offset as i32 - self.display_offset() as i32;
        if delta != 0 {
            self.term.scroll_display(Scroll::Delta(delta));
        }
    }

    // iTerm/Zed-style clear: wipe scrollback and screen, then move the cursor
    // row to the top so the shell prompt stays visible. No-op on the alternate
    // screen (a full-screen TUI owns the whole grid).
    fn clear_keep_prompt(&mut self) {
        if self.term.mode().contains(TermMode::ALT_SCREEN) {
            return;
        }
        self.primary_origin_complete = false;
        self.retained_generation = None;
        self.selection_epoch = next_selection_epoch();
        let cursor = self.term.grid().cursor.point;
        let prompt_row: Vec<Cell> = (0..self.cols)
            .map(|col| self.term.grid()[cursor.line][Column(col)].clone())
            .collect();
        let grid = self.term.grid_mut();
        grid.clear_history();
        if cursor.line.0 > 0 {
            grid.reset_region(..cursor.line);
        }
        for (col, cell) in prompt_row.into_iter().enumerate() {
            grid[Line(0)][Column(col)] = cell;
        }
        grid.cursor.point = Point::new(Line(0), cursor.column);
        if self.rows > 1 {
            grid.reset_region(Line(1)..);
        }
        self.term.scroll_display(Scroll::Bottom);
    }

    fn display_offset(&self) -> usize {
        self.term.grid().display_offset()
    }

    fn has_history_above_viewport(&self) -> bool {
        let grid = self.term.grid();
        let visible_top = -(grid.display_offset() as i32);
        visible_top > grid.topmost_line().0
    }

    fn total_lines(&self) -> usize {
        self.term.grid().total_lines().max(self.rows)
    }

    fn primary_history(&self) -> Option<(usize, Vec<(String, bool)>)> {
        let grid = if self.term.mode().contains(TermMode::ALT_SCREEN) {
            self.hidden_primary.as_ref()?
        } else {
            self.term.grid()
        };
        let cols = grid.columns();
        let history = (grid.topmost_line().0..0).map(|row| {
            let cells = &grid[Line(row)];
            let wrapped = cells[Column(cols - 1)].flags.contains(Flags::WRAPLINE);
            (history_row_data(cols, |col| &cells[Column(col)], wrapped), wrapped)
        }).collect();
        Some((grid.display_offset(), history))
    }

    fn primary_origin_complete(&self) -> bool {
        self.primary_origin_complete
            && (!self.term.mode().contains(TermMode::ALT_SCREEN) || self.hidden_primary.is_some())
    }

    fn selection_epoch(&self) -> u64 {
        self.selection_epoch
    }

    fn parsed_history_export(&self, max_chars: usize, max_lines: usize) -> TerminalHistoryExport {
        compact_grid_export(self.term.grid(), max_chars, max_lines)
    }

    fn retained_primary(
        &self,
        max_chars: usize,
        max_lines: usize,
    ) -> Option<(u64, TerminalHistoryExport)> {
        let generation = self.retained_generation?;
        let alternate = self.term.mode().contains(TermMode::ALT_SCREEN);
        let grid = if alternate {
            self.hidden_primary.as_ref()?
        } else {
            self.term.grid()
        };
        if grid.columns() != self.cols
            || grid.screen_lines() != self.rows
            || grid.history_size() >= self.scrollback
        {
            return None;
        }
        let mut export = compact_grid_export(grid, max_chars, max_lines);
        if alternate {
            // The active keyframe will switch buffers. Save the primary
            // cursor too so the first output after 1049l lands on its row.
            let point = grid.cursor.point;
            let cursor = format!("\x1b[{};{}H", point.line.0 + 1, point.column.0 + 1);
            if export.data.chars().count() + cursor.len() > max_chars {
                export.char_limit_truncated = true;
            } else {
                export.data.push_str(&cursor);
            }
        }
        Some((generation, export))
    }

    // Word/line selection via alacritty's own semantic + line search (the
    // canonical implementation, driven by its semantic_escape_chars), so we
    // don't hand-roll word boundaries. Input/output are in absolute buffer
    // coordinates (line 0 = oldest); the end column is exclusive.
    fn selection_span(
        &self,
        line: i32,
        col: usize,
        kind: TerminalSelectionSpanKind,
    ) -> Option<TerminalSelectionSpan> {
        let grid = self.term.grid();
        let cols = grid.columns();
        if cols == 0 {
            return None;
        }
        let history = grid.history_size() as i32;
        let grid_line = Line(line - history);
        if grid_line < grid.topmost_line() || grid_line > grid.bottommost_line() {
            return None;
        }
        let point = Point::new(grid_line, Column(col.min(cols - 1)));
        // Nothing to select on a blank cell (e.g. a double-click past the text).
        if matches!(kind, TerminalSelectionSpanKind::Word)
            && matches!(grid[point.line][point.column].c, ' ' | '\0')
        {
            return None;
        }
        let (start, end) = match kind {
            TerminalSelectionSpanKind::Word => (
                self.term.semantic_search_left(point),
                self.term.semantic_search_right(point),
            ),
            TerminalSelectionSpanKind::Line => (
                self.term.line_search_left(point),
                self.term.line_search_right(point),
            ),
        };
        // Alacritty's end column is inclusive; widen past a trailing wide char.
        let end_width = if grid[end.line][end.column].flags.contains(Flags::WIDE_CHAR) {
            2
        } else {
            1
        };
        Some(TerminalSelectionSpan {
            start_line: start.line.0 + history,
            start_col: start.column.0,
            end_line: end.line.0 + history,
            end_col: end.column.0 + end_width,
        })
    }

    fn snapshot(&mut self, scroll_pixel_offset: f64, include_data: bool) -> TerminalScreenSnapshot {
        let cols = self.term.columns();
        let rows = self.term.screen_lines();
        let total_lines = self.term.grid().total_lines().max(rows);
        let display_offset = self.term.grid().display_offset();
        let input_mode = terminal_input_mode(&self.term);
        let application_cursor = self.term.mode().contains(TermMode::APP_CURSOR);

        // `display_iter` yields the visible viewport; map each term line to a
        // 0..rows viewport row by adding the display offset. Overscan context
        // for smooth remote scrolling is produced separately by
        // `remote_viewport_snapshot` (scroll + stack), not here.
        let content = self.term.renderable_content();
        let cursor_point = content.cursor.point;
        let cursor_shape = content.cursor.shape;
        let cursor_visible =
            content.mode.contains(TermMode::SHOW_CURSOR) && cursor_shape != CursorShape::Hidden;

        let mut cells = Vec::new();
        let mut wrapped_rows = vec![false; rows];
        for indexed in content.display_iter {
            let row = indexed.point.line.0 + display_offset as i32;
            if row < 0 || row as usize >= rows {
                continue;
            }
            let col = indexed.point.column.0;
            if col >= cols {
                continue;
            }
            let cell = indexed.cell;
            // WRAPLINE sits on the last cell of a soft-wrapped row; record it
            // before any spacer/blank skip so copy knows this row has no hard
            // line break (mirrors alacritty's own line_to_string).
            if cell.flags.contains(Flags::WRAPLINE)
                && let Some(slot) = wrapped_rows.get_mut(row as usize)
            {
                *slot = true;
            }
            // Wide-char spacers carry no glyph of their own; the leading cell
            // already reports width 2.
            if cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }
            let mut text = String::new();
            if cell.c != '\0' && !cell.c.is_control() {
                text.push(cell.c);
            }
            if let Some(zerowidth) = cell.zerowidth() {
                for ch in zerowidth {
                    if !ch.is_control() {
                        text.push(*ch);
                    }
                }
            }
            let fg = terminal_screen_color(cell.fg);
            let bg = terminal_screen_color(cell.bg);
            // Skip blank, default-styled cells so the consumer's own theme
            // background shows through (and the snapshot stays compact). An
            // unwritten alacritty cell is a space (`' '`), not `\0`, so trim
            // before testing -- otherwise trailing run-of-spaces leak into the
            // snapshot and into selection/URL reconstruction. Middle spaces are
            // rebuilt from cell-column gaps by consumers; styled/colored spaces
            // (non-default bg or visuals) are kept.
            if text.trim().is_empty()
                && bg == TerminalScreenColor::Default
                && !cell_has_visuals(cell)
            {
                continue;
            }
            cells.push(TerminalScreenCellSnapshot {
                row,
                col,
                text,
                width: if cell.flags.contains(Flags::WIDE_CHAR) {
                    2
                } else {
                    1
                },
                fg,
                bg,
                bold: cell.flags.contains(Flags::BOLD),
                dim: cell.flags.contains(Flags::DIM),
                italic: cell.flags.contains(Flags::ITALIC),
                underline: terminal_screen_underline(cell.flags),
                underline_color: cell
                    .underline_color()
                    .map(terminal_screen_color)
                    .filter(|color| *color != TerminalScreenColor::Default),
                link: cell.hyperlink().map(|link| link.uri().to_string()),
                inverse: cell.flags.contains(Flags::INVERSE),
                hidden: cell.flags.contains(Flags::HIDDEN),
                strikeout: cell.flags.contains(Flags::STRIKEOUT),
            });
        }

        // Hide the cursor when its line has scrolled out of the viewport.
        let cursor_row = cursor_point.line.0 + display_offset as i32;
        let mut cursor = TerminalScreenCursorSnapshot {
            row: 0,
            col: 0,
            visible: false,
            shape: terminal_screen_cursor_shape(cursor_shape),
        };
        let cursor_in_viewport = cursor_row >= 0 && (cursor_row as usize) < rows;
        if cursor_in_viewport {
            cursor.row = cursor_row as usize;
            cursor.col = cursor_point.column.0.min(cols.saturating_sub(1));
            cursor.visible = cursor_visible;
        }

        let data = if include_data {
            // Prefix the painted cells with the active DEC modes so a fresh
            // viewer that replays this keyframe restores the *state*, not just
            // the glyphs: an alt-screen TUI must re-enter the alternate buffer
            // before the repaint paints into it, and a mouse-tracking app needs
            // its tracking mode back so wheel scrolling is forwarded.
            let mut data = terminal_keyframe_mode_prefix(&input_mode);
            data.push_str(&terminal_snapshot_data(cols, rows, &cells, &cursor, cursor_in_viewport));
            data
        } else {
            String::new()
        };

        TerminalScreenSnapshot {
            data,
            cols,
            rows,
            total_lines,
            display_offset,
            margin_rows: 0,
            margin_rows_below: 0,
            scroll_pixel_offset,
            application_cursor,
            input_mode,
            title: self.title.clone(),
            wrapped_rows,
            prompt_marks: Vec::new(),
            images: Vec::new(),
            cells,
            cursor,
        }
    }
}

impl TerminalScreenWorker {
    fn new(engine: Box<dyn VtEngine>) -> Self {
        Self {
            engine,
            prompt_marks: Vec::new(),
            prompt_mark_carry: Vec::new(),
            images: Vec::new(),
            image_capture: None,
            next_image_id: 0,
            kitty: KittyGraphics::new(),
        }
    }

    /// Grid and cursor state a kitty command needs when it completes.
    fn kitty_context(&self) -> KittyContext {
        let (cols, rows) = self.engine.size();
        let (line, col) = self.engine.cursor_buffer_position();
        KittyContext {
            cursor_line: line.max(0) as usize,
            cursor_col: col,
            alt_screen: self.engine.input_mode().alternate_screen,
            cols,
            rows,
            cell_width: TERMINAL_CELL_WIDTH_PX,
            cell_height: TERMINAL_CELL_HEIGHT_PX,
        }
    }

    /// Replay updates state but never emits query replies or transient events.
    fn feed(&mut self, bytes: &[u8], answer_queries: bool) {
        self.advance_with_intercepts(bytes);
        self.engine.finish_feed(answer_queries);
    }

    /// Advance the parser around the sequences alacritty ignores but we
    /// handle ourselves: OSC 133;A prompt marks (cursor sampled where the
    /// prompt is about to print) and OSC 1337 inline images (payload kept
    /// out of the VT parser entirely). A tail that could be a split
    /// sequence start is held back until the next feed.
    fn advance_with_intercepts(&mut self, bytes: &[u8]) {
        const MARK: &[u8] = b"\x1b]133;A";
        const IMAGE: &[u8] = b"\x1b]1337;File=";
        let carried;
        let data: &[u8] = if self.prompt_mark_carry.is_empty() {
            bytes
        } else {
            carried = [std::mem::take(&mut self.prompt_mark_carry), bytes.to_vec()].concat();
            &carried
        };

        let mut start = 0;
        let mut index = 0;
        if self.image_capture.is_some() {
            index = self.continue_image_capture(data, 0);
            start = index;
            if self.image_capture.is_some() {
                return;
            }
        }
        if self.kitty.capturing() {
            self.engine.flush_synchronized_update();
            let ctx = self.kitty_context();
            index = self.kitty.continue_capture(data, 0, &ctx);
            start = index;
            if self.kitty.capturing() {
                return;
            }
        }
        while index < data.len() {
            if data[index..].starts_with(MARK) {
                self.engine.advance(&data[start..index]);
                self.engine.flush_synchronized_update();
                self.record_prompt_mark();
                // The parser still receives the marker; Codux records it here.
                start = index;
                index += MARK.len();
            } else if data[index..].starts_with(IMAGE) {
                self.engine.advance(&data[start..index]);
                self.image_capture = Some(TerminalImageCapture {
                    buffer: Vec::new(),
                    overflowed: false,
                });
                index = self.continue_image_capture(data, index + IMAGE.len());
                start = index;
                if self.image_capture.is_some() {
                    return;
                }
            } else if data[index..].starts_with(KITTY_PREFIX) {
                // Kitty graphics: the payload never reaches the VT parser, so
                // both engines behave the same and store nothing twice.
                self.engine.advance(&data[start..index]);
                self.engine.flush_synchronized_update();
                self.kitty.begin_capture();
                let ctx = self.kitty_context();
                index = self.kitty.continue_capture(data, index + KITTY_PREFIX.len(), &ctx);
                start = index;
                if self.kitty.capturing() {
                    return;
                }
            } else {
                index += 1;
            }
        }

        let mut held = data.len();
        for candidate in data.len().saturating_sub(IMAGE.len() - 1).max(start)..data.len() {
            let suffix = &data[candidate..];
            if MARK.starts_with(suffix)
                || IMAGE.starts_with(suffix)
                || KITTY_PREFIX.starts_with(suffix)
            {
                held = candidate;
                break;
            }
        }
        self.engine.advance(&data[start..held]);
        self.prompt_mark_carry = data[held..].to_vec();
    }

    /// Consume capture bytes until BEL / ST; returns the index just past the
    /// terminator, or `data.len()` when the capture continues into the next
    /// feed. The payload never reaches the VT parser.
    fn continue_image_capture(&mut self, data: &[u8], from: usize) -> usize {
        // Encoded base64 cap (~24MB decoded), far above realistic previews.
        const IMAGE_CAPTURE_MAX: usize = 32 * 1024 * 1024;

        // Terminator split across feeds: buffered trailing ESC + leading '\'.
        if from < data.len()
            && data[from] == b'\\'
            && self
                .image_capture
                .as_mut()
                .is_some_and(|capture| capture.buffer.last() == Some(&0x1b))
        {
            if let Some(capture) = self.image_capture.as_mut() {
                capture.buffer.pop();
            }
            self.finish_image_capture();
            return from + 1;
        }

        let mut index = from;
        while index < data.len() {
            let byte = data[index];
            if byte == 0x07 {
                self.append_image_capture(&data[from..index], IMAGE_CAPTURE_MAX);
                self.finish_image_capture();
                return index + 1;
            }
            if byte == 0x1b && data.get(index + 1) == Some(&b'\\') {
                self.append_image_capture(&data[from..index], IMAGE_CAPTURE_MAX);
                self.finish_image_capture();
                return index + 2;
            }
            index += 1;
        }
        self.append_image_capture(&data[from..], IMAGE_CAPTURE_MAX);
        data.len()
    }

    fn append_image_capture(&mut self, bytes: &[u8], max: usize) {
        let Some(capture) = self.image_capture.as_mut() else {
            return;
        };
        if capture.overflowed || capture.buffer.len() + bytes.len() > max {
            capture.overflowed = true;
            // Keep only a possible trailing ESC for terminator detection.
            capture.buffer.clear();
            if bytes.last() == Some(&0x1b) {
                capture.buffer.push(0x1b);
            }
            return;
        }
        capture.buffer.extend_from_slice(bytes);
    }

    fn finish_image_capture(&mut self) {
        let Some(capture) = self.image_capture.take() else {
            return;
        };
        if capture.overflowed {
            return;
        }
        let buffer = capture.buffer;
        let Some(colon) = buffer.iter().position(|byte| *byte == b':') else {
            return;
        };
        let mut inline = false;
        let mut width_arg = None;
        let mut height_arg = None;
        for pair in String::from_utf8_lossy(&buffer[..colon]).split(';') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            match key {
                "inline" => inline = value == "1",
                "width" => width_arg = Some(value.to_string()),
                "height" => height_arg = Some(value.to_string()),
                _ => {}
            }
        }
        // Non-inline OSC 1337 files are downloads, which we don't accept.
        if !inline {
            return;
        }
        let payload: Vec<u8> = buffer[colon + 1..]
            .iter()
            .copied()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        let Ok(data) = general_purpose::STANDARD.decode(&payload) else {
            return;
        };
        let Ok(dimensions) = imagesize::blob_size(&data) else {
            return;
        };
        let (screen_cols, screen_rows) = self.engine.size();
        let (cols, rows) = terminal_image_cell_span(
            dimensions.width,
            dimensions.height,
            width_arg.as_deref(),
            height_arg.as_deref(),
            screen_cols,
            screen_rows,
        );
        self.engine.flush_synchronized_update();
        let (line, col) = self.engine.cursor_buffer_position();
        let line = line.max(0) as usize;
        let id = self.next_image_id;
        self.next_image_id += 1;
        self.images.push(StoredInlineImage {
            id,
            line,
            col,
            rows,
            cols,
            alt_screen: self.engine.input_mode().alternate_screen,
            pixel_width: dimensions.width as u32,
            pixel_height: dimensions.height as u32,
            data: Arc::new(data),
        });
        self.enforce_image_budget();
        // Reserve grid rows: the cursor lands on the line below the image,
        // scrolling the buffer as needed (iTerm2 semantics).
        self.engine.advance("\r\n".repeat(rows).as_bytes());
    }

    // Newest images win; a preview-heavy session can't grow unbounded.
    fn enforce_image_budget(&mut self) {
        const MAX_IMAGES: usize = 32;
        // Conservative: this engine also runs inside the mobile app.
        const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
        while self.images.len() > MAX_IMAGES
            || self
                .images
                .iter()
                .map(|image| image.data.len())
                .sum::<usize>()
                > MAX_TOTAL_BYTES
        {
            self.images.remove(0);
        }
    }

    fn record_prompt_mark(&mut self) {
        let (line, _) = self.engine.cursor_buffer_position();
        if line < 0 {
            return;
        }
        let line = line as usize;
        if self.prompt_marks.last() == Some(&line) {
            return;
        }
        self.prompt_marks.push(line);
        if self.prompt_marks.len() > 500 {
            self.prompt_marks.remove(0);
        }
    }

    fn retained_prompt_marks(&self, total_lines: usize) -> Vec<usize> {
        let mut marks: Vec<usize> = self
            .prompt_marks
            .iter()
            .copied()
            .filter(|line| *line < total_lines)
            .collect();
        marks.sort_unstable();
        marks.dedup();
        marks
    }

    fn run(mut self, rx: mpsc::Receiver<TerminalScreenCommand>) {
        let mut deferred = None;
        loop {
            let command = match deferred.take() {
                Some(command) => command,
                None => match rx.recv() {
                    Ok(command) => command,
                    Err(_) => break,
                },
            };
            match command {
                TerminalScreenCommand::Process(bytes) => self.feed(&bytes, true),
                TerminalScreenCommand::ProcessReplay(bytes) => self.feed(&bytes, false),
                TerminalScreenCommand::ProcessKeyframe(bytes) => {
                    let prepared = self.engine.prepare_keyframe(&bytes);
                    for chunk in prepared.as_deref().unwrap_or(&bytes).chunks(PROCESS_CHUNK_BYTES) {
                        self.feed(chunk, false);
                    }
                }
                TerminalScreenCommand::ReplaceVisible(bytes) => {
                    let prepared = self.engine.prepare_keyframe(&bytes);
                    let bytes = prepared.as_deref().unwrap_or(&bytes);
                    let targets_alternate_screen = bytes.starts_with(b"\x1b[?1049h");
                    self.engine.set_alternate_screen(targets_alternate_screen);
                    // The explicit buffer switch owns the transition.
                    let bytes = bytes.strip_prefix(b"\x1b[?1049h")
                        .or_else(|| bytes.strip_prefix(b"\x1b[?1049l"))
                        .unwrap_or(&bytes);
                    if let Some(index) = bytes.windows(4).position(|window| window == b"\x1b[2J") {
                        self.feed(&bytes[..index], false);
                        self.engine.reset_visible_grid();
                        self.feed(&bytes[index + 4..], false);
                    } else {
                        self.engine.reset_visible_grid();
                        self.feed(&bytes, false);
                    }
                }
                TerminalScreenCommand::RestoreWrappedRows(wrapped_rows) => {
                    self.engine.restore_visible_wrapped_rows(&wrapped_rows);
                }
                TerminalScreenCommand::SetEventSink(sink) => {
                    self.engine.set_event_sink(sink);
                }
                TerminalScreenCommand::SetQueryColors(colors) => {
                    self.engine.set_query_colors(colors);
                }
                TerminalScreenCommand::Resize { mut cols, mut rows } => {
                    // Layout settling queues resizes back-to-back, and every
                    // column change reflows the whole scrollback. Collapse a
                    // consecutive run of resizes into the final one; ordering
                    // relative to other commands is preserved.
                    while let Ok(following) = rx.try_recv() {
                        match following {
                            TerminalScreenCommand::Resize {
                                cols: next_cols,
                                rows: next_rows,
                            } => {
                                cols = next_cols;
                                rows = next_rows;
                            }
                            other => {
                                deferred = Some(other);
                                break;
                            }
                        }
                    }
                    self.engine.resize(cols, rows);
                }
                TerminalScreenCommand::ScrollLines(lines) => self.engine.scroll_lines(lines),
                TerminalScreenCommand::SetScrollback(scrollback) => {
                    self.engine.set_scrollback(scrollback)
                }
                TerminalScreenCommand::ScrollToBottom => {
                    self.engine.scroll_to_bottom();
                }
                TerminalScreenCommand::ScrollToOffset(offset) => {
                    self.engine.scroll_to_offset(offset)
                }
                TerminalScreenCommand::PrimaryHistory(reply) => {
                    let _ = reply.send(self.engine.primary_history());
                }
                TerminalScreenCommand::DisplayOffset(reply) => {
                    let _ = reply.send(self.engine.display_offset());
                }
                TerminalScreenCommand::SelectionEpoch(reply) => {
                    let _ = reply.send(self.engine.selection_epoch());
                }
                TerminalScreenCommand::InputMode(reply) => {
                    let _ = reply.send(self.engine.input_mode());
                }
                TerminalScreenCommand::HasHistoryAboveViewport(reply) => {
                    let _ = reply.send(self.engine.has_history_above_viewport());
                }
                TerminalScreenCommand::Snapshot {
                    scroll_pixel_offset,
                    include_data,
                    reply,
                } => {
                    let _ = reply.send(self.snapshot(scroll_pixel_offset, include_data));
                }
                TerminalScreenCommand::SnapshotAtOffset { offset, reply } => {
                    let saved = self.engine.display_offset();
                    self.engine.scroll_to_offset(offset);
                    let snapshot = self.snapshot(0.0, true);
                    self.engine.scroll_to_offset(saved);
                    let _ = reply.send(snapshot);
                }
                TerminalScreenCommand::BaselineSnapshot {
                    paired,
                    max_chars,
                    max_lines,
                    viewport_max_lines,
                    reply,
                } => {
                    let saved = self.engine.display_offset();
                    let primary_origin_complete = self.engine.primary_origin_complete();
                    let retained = if paired {
                        self.engine.retained_primary(max_chars, max_lines)
                    } else {
                        None
                    };
                    let (retained_generation, history) = match retained {
                        Some((generation, export)) => (Some(generation), Some(export)),
                        None => (
                            None,
                            (!self.engine.input_mode().alternate_screen)
                                .then(|| self.engine.parsed_history_export(max_chars, max_lines)),
                        ),
                    };
                    let snapshot = match viewport_max_lines {
                        Some(max_lines) => self.remote_viewport_snapshot(0, 0, max_lines),
                        None => {
                            self.engine.scroll_to_offset(0);
                            self.snapshot(0.0, true)
                        }
                    };
                    self.engine.scroll_to_offset(saved);
                    let _ = reply.send(HeadlessTerminalBaselineSnapshot {
                        retained_generation,
                        history,
                        primary_origin_complete,
                        snapshot,
                    });
                }
                TerminalScreenCommand::RemoteViewportSnapshot {
                    display_offset,
                    overscan_rows,
                    max_lines,
                    reply,
                } => {
                    let saved = self.engine.display_offset();
                    let snapshot =
                        self.remote_viewport_snapshot(display_offset, overscan_rows, max_lines);
                    self.engine.scroll_to_offset(saved);
                    let _ = reply.send(snapshot);
                }
                TerminalScreenCommand::SelectionSpan {
                    line,
                    col,
                    kind,
                    reply,
                } => {
                    let _ = reply.send(self.engine.selection_span(line, col, kind));
                }
                TerminalScreenCommand::Clear => {
                    self.engine.clear();
                    self.prompt_marks.clear();
                    self.prompt_mark_carry.clear();
                    self.images.clear();
                    self.image_capture = None;
                    self.next_image_id = 0;
                    self.kitty.clear();
                }
                TerminalScreenCommand::ClearKeepPrompt => self.engine.clear_keep_prompt(),
            }
        }
    }

    fn remote_viewport_snapshot(
        &mut self,
        display_offset: usize,
        overscan_rows: usize,
        max_lines: usize,
    ) -> TerminalScreenSnapshot {
        let (_, rows) = self.engine.size();
        let total = self.engine.total_lines().max(rows);
        let visible_total = if max_lines == 0 {
            total
        } else {
            total.min(max_lines.max(rows))
        };
        let max_offset = visible_total.saturating_sub(rows);
        let display_offset = display_offset.min(max_offset);
        let above_offset = display_offset
            .saturating_add(rows)
            .saturating_add(overscan_rows)
            .min(max_offset);
        self.engine.scroll_to_offset(above_offset);
        let above = self.snapshot(0.0, true);
        self.engine.scroll_to_offset(display_offset);
        let viewport = self.snapshot(0.0, true);
        let below = if display_offset > 0 && overscan_rows > 0 {
            let below_offset = display_offset.saturating_sub(rows + overscan_rows);
            self.engine.scroll_to_offset(below_offset);
            Some(self.snapshot(0.0, true))
        } else {
            None
        };
        let mut snapshot = stack_scrolled_snapshots(&above, &viewport, below.as_ref());
        snapshot.total_lines = visible_total;
        snapshot.display_offset = display_offset;
        snapshot
    }

    fn snapshot(&mut self, scroll_pixel_offset: f64, include_data: bool) -> TerminalScreenSnapshot {
        let mut snapshot = self.engine.snapshot(scroll_pixel_offset, include_data);
        snapshot.prompt_marks = self.retained_prompt_marks(snapshot.total_lines);
        snapshot.images = self.viewport_images(
            snapshot.total_lines,
            snapshot.rows,
            snapshot.display_offset,
            snapshot.input_mode.alternate_screen,
        );
        snapshot
    }

    fn viewport_images(
        &mut self,
        total_lines: usize,
        rows: usize,
        display_offset: usize,
        alt_active: bool,
    ) -> Vec<TerminalScreenImage> {
        // Alt-screen images die with the alt screen; primary images that
        // scrolled out of the retained buffer are gone for good.
        self.images
            .retain(|image| image.line < total_lines && (!image.alt_screen || alt_active));
        let viewport_top = (total_lines - rows.min(total_lines)) as i64 - display_offset as i64;
        let mut images: Vec<TerminalScreenImage> = self
            .images
            .iter()
            .filter(|image| image.alt_screen == alt_active)
            .filter_map(|image| {
                let row = image.line as i64 - viewport_top;
                (row + image.rows as i64 > 0 && row < rows as i64).then(|| TerminalScreenImage {
                    id: image.id,
                    row: row as i32,
                    col: image.col,
                    rows: image.rows,
                    cols: image.cols,
                    data: image.data.clone(),
                    format: TerminalImageFormat::Encoded,
                    pixel_width: image.pixel_width,
                    pixel_height: image.pixel_height,
                    source_x: 0,
                    source_y: 0,
                    source_width: image.pixel_width,
                    source_height: image.pixel_height,
                    offset_x: 0,
                    offset_y: 0,
                    z_index: 0,
                    fit: TerminalImageFit::Contain,
                })
            })
            .collect();
        // Kitty placements come last; the renderer sorts by z-index.
        images.extend(
            self.kitty
                .viewport(total_lines, rows, display_offset, alt_active),
        );
        images
    }
}

/// DEC-mode prefix for a keyframe so a viewer that replays it restores the
/// active modes alongside the painted cells. Emitted before the repaint: the
/// alt-screen enter must precede the paint so it lands in the alternate buffer,
/// and the mouse / cursor-key modes make the viewer forward wheel and arrow
/// input instead of scrolling its local history.
fn terminal_keyframe_mode_prefix(mode: &TerminalInputMode) -> String {
    let mut out = if mode.alternate_screen {
        "\x1b[?1049h".to_string()
    } else {
        "\x1b[?1049l".to_string()
    };
    if mode.application_cursor {
        out.push_str("\x1b[?1h");
    }
    if mode.bracketed_paste {
        out.push_str("\x1b[?2004h");
    }
    if mode.focus_in_out {
        out.push_str("\x1b[?1004h");
    }
    // Pick the highest-granularity mouse tracking that is active; the coarser
    // modes are subsumed by it on the receiving terminal.
    if mode.mouse_motion {
        out.push_str("\x1b[?1003h");
    } else if mode.mouse_drag {
        out.push_str("\x1b[?1002h");
    } else if mode.mouse_tracking {
        out.push_str("\x1b[?1000h");
    }
    if mode.utf8_mouse {
        out.push_str("\x1b[?1005h");
    }
    if mode.sgr_mouse {
        out.push_str("\x1b[?1006h");
    }
    if mode.alternate_scroll {
        out.push_str("\x1b[?1007h");
    }
    // Kitty keyboard flags (CSI = flags ; 1 u sets them outright).
    if mode.kitty_flags != 0 {
        out.push_str(&format!("\x1b[={};1u", mode.kitty_flags));
    }
    out
}

fn terminal_input_mode(term: &Term<HeadlessEventProxy>) -> TerminalInputMode {
    let mode = term.mode();
    let mut kitty_flags = 0u8;
    for (flag, bit) in [
        (TermMode::DISAMBIGUATE_ESC_CODES, 1u8),
        (TermMode::REPORT_EVENT_TYPES, 2),
        (TermMode::REPORT_ALTERNATE_KEYS, 4),
        (TermMode::REPORT_ALL_KEYS_AS_ESC, 8),
        (TermMode::REPORT_ASSOCIATED_TEXT, 16),
    ] {
        if mode.contains(flag) {
            kitty_flags |= bit;
        }
    }
    TerminalInputMode {
        application_cursor: mode.contains(TermMode::APP_CURSOR),
        alternate_screen: mode.contains(TermMode::ALT_SCREEN),
        alternate_scroll: mode.contains(TermMode::ALTERNATE_SCROLL),
        bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
        focus_in_out: mode.contains(TermMode::FOCUS_IN_OUT),
        mouse_tracking: mode.intersects(TermMode::MOUSE_MODE),
        mouse_motion: mode.contains(TermMode::MOUSE_MOTION),
        mouse_drag: mode.contains(TermMode::MOUSE_DRAG),
        sgr_mouse: mode.contains(TermMode::SGR_MOUSE),
        utf8_mouse: mode.contains(TermMode::UTF8_MOUSE),
        kitty_flags,
    }
}

/// Whether a blank cell still carries visible styling, so it must be retained
/// in the snapshot even with no glyph and a default background.
fn cell_has_visuals(cell: &Cell) -> bool {
    cell.flags.intersects(
        Flags::BOLD
            | Flags::ITALIC
            | Flags::DIM
            | Flags::INVERSE
            | Flags::HIDDEN
            | Flags::STRIKEOUT
            | Flags::ALL_UNDERLINES,
    ) || terminal_screen_color(cell.fg) != TerminalScreenColor::Default
}

/// Map an alacritty cell color to the engine-neutral snapshot color. Named ANSI
/// colors (0–15) become palette indices so the consumer's theme resolves them;
/// the semantic foreground/background/cursor names collapse to `Default`.
fn terminal_screen_color(color: Color) -> TerminalScreenColor {
    match color {
        Color::Named(named) => match named {
            NamedColor::Foreground
            | NamedColor::Background
            | NamedColor::Cursor
            | NamedColor::DimForeground
            | NamedColor::BrightForeground => TerminalScreenColor::Default,
            other => {
                let index = other as usize;
                if index < 16 {
                    TerminalScreenColor::Indexed { index: index as u8 }
                } else {
                    TerminalScreenColor::Default
                }
            }
        },
        Color::Spec(rgb) => TerminalScreenColor::Rgb {
            r: rgb.r,
            g: rgb.g,
            b: rgb.b,
        },
        Color::Indexed(index) => TerminalScreenColor::Indexed { index },
    }
}

/// Map an image's pixel size plus optional iTerm2 width/height args ("N"
/// cells, "Npx", "N%", "auto") to a cell-grid span. Sizing uses the nominal
/// cell (real metrics live in the renderer, which aspect-fits inside the
/// reserved box).
fn terminal_image_cell_span(
    px_width: usize,
    px_height: usize,
    width_arg: Option<&str>,
    height_arg: Option<&str>,
    grid_cols: usize,
    grid_rows: usize,
) -> (usize, usize) {
    const CELL_W: f64 = TERMINAL_CELL_WIDTH_PX as f64;
    const CELL_H: f64 = TERMINAL_CELL_HEIGHT_PX as f64;
    const MAX_ROWS: usize = 500;
    let px_width = px_width.max(1) as f64;
    let px_height = px_height.max(1) as f64;

    let parse = |arg: Option<&str>, grid: usize, cell: f64| -> Option<f64> {
        let arg = arg?;
        if arg == "auto" {
            return None;
        }
        if let Some(percent) = arg.strip_suffix('%') {
            return Some(grid as f64 * percent.parse::<f64>().ok()? / 100.0);
        }
        if let Some(pixels) = arg.strip_suffix("px") {
            return Some(pixels.parse::<f64>().ok()? / cell);
        }
        arg.parse::<f64>().ok()
    };

    let explicit_cols = parse(width_arg, grid_cols, CELL_W);
    let explicit_rows = parse(height_arg, grid_rows, CELL_H);
    let (cols, rows) = match (explicit_cols, explicit_rows) {
        (Some(cols), Some(rows)) => (cols, rows),
        (Some(cols), None) => (cols, px_height * (cols * CELL_W / px_width) / CELL_H),
        (None, Some(rows)) => (px_width * (rows * CELL_H / px_height) / CELL_W, rows),
        (None, None) => {
            let mut cols = px_width / CELL_W;
            let mut rows = px_height / CELL_H;
            if cols > grid_cols as f64 {
                rows *= grid_cols as f64 / cols;
                cols = grid_cols as f64;
            }
            (cols, rows)
        }
    };
    (
        (cols.ceil() as usize).clamp(1, grid_cols.max(1)),
        (rows.ceil() as usize).clamp(1, MAX_ROWS),
    )
}

fn terminal_screen_underline(flags: Flags) -> TerminalScreenUnderline {
    if flags.contains(Flags::UNDERCURL) {
        TerminalScreenUnderline::Curly
    } else if flags.contains(Flags::DOUBLE_UNDERLINE) {
        TerminalScreenUnderline::Double
    } else if flags.contains(Flags::DOTTED_UNDERLINE) {
        TerminalScreenUnderline::Dotted
    } else if flags.contains(Flags::DASHED_UNDERLINE) {
        TerminalScreenUnderline::Dashed
    } else if flags.contains(Flags::UNDERLINE) {
        TerminalScreenUnderline::Single
    } else {
        TerminalScreenUnderline::None
    }
}

fn terminal_screen_cursor_shape(shape: CursorShape) -> TerminalScreenCursorShape {
    match shape {
        CursorShape::Block => TerminalScreenCursorShape::Block,
        CursorShape::Beam => TerminalScreenCursorShape::Beam,
        CursorShape::Underline => TerminalScreenCursorShape::Underline,
        CursorShape::HollowBlock => TerminalScreenCursorShape::HollowBlock,
        CursorShape::Hidden => TerminalScreenCursorShape::Block,
    }
}

#[derive(Clone, PartialEq, Eq)]
struct SnapshotCellStyle {
    fg: TerminalScreenColor,
    bg: TerminalScreenColor,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: TerminalScreenUnderline,
    underline_color: Option<TerminalScreenColor>,
    link: Option<String>,
    inverse: bool,
    hidden: bool,
    strikeout: bool,
}

impl Default for SnapshotCellStyle {
    fn default() -> Self {
        Self {
            fg: TerminalScreenColor::Default,
            bg: TerminalScreenColor::Default,
            bold: false,
            dim: false,
            italic: false,
            underline: TerminalScreenUnderline::None,
            underline_color: None,
            link: None,
            inverse: false,
            hidden: false,
            strikeout: false,
        }
    }
}

impl From<&TerminalScreenCellSnapshot> for SnapshotCellStyle {
    fn from(cell: &TerminalScreenCellSnapshot) -> Self {
        Self {
            fg: cell.fg.clone(),
            bg: cell.bg.clone(),
            bold: cell.bold,
            dim: cell.dim,
            italic: cell.italic,
            underline: cell.underline,
            underline_color: cell.underline_color.clone(),
            link: cell.link.clone(),
            inverse: cell.inverse,
            hidden: cell.hidden,
            strikeout: cell.strikeout,
        }
    }
}

#[derive(Clone)]
struct SnapshotScreenCell {
    text: String,
    width: usize,
    style: SnapshotCellStyle,
}

impl From<&Cell> for SnapshotCellStyle {
    fn from(cell: &Cell) -> Self {
        Self {
            fg: terminal_screen_color(cell.fg),
            bg: terminal_screen_color(cell.bg),
            bold: cell.flags.contains(Flags::BOLD),
            dim: cell.flags.contains(Flags::DIM),
            italic: cell.flags.contains(Flags::ITALIC),
            underline: terminal_screen_underline(cell.flags),
            underline_color: cell
                .underline_color()
                .map(terminal_screen_color)
                .filter(|color| *color != TerminalScreenColor::Default),
            link: cell.hyperlink().map(|link| link.uri().to_string()),
            inverse: cell.flags.contains(Flags::INVERSE),
            hidden: cell.flags.contains(Flags::HIDDEN),
            strikeout: cell.flags.contains(Flags::STRIKEOUT),
        }
    }
}

fn history_row_data<'a>(cols: usize, cell_at: impl Fn(usize) -> &'a Cell, wrapped: bool) -> String {
    let last = if wrapped {
        Some(cols - 1)
    } else {
        (0..cols).rev().find(|&col| {
            let cell = cell_at(col);
            (!cell.c.is_whitespace() && cell.c != '\0')
                || SnapshotCellStyle::from(cell) != SnapshotCellStyle::default()
                || cell.zerowidth().is_some_and(|chars| !chars.is_empty())
        })
    };
    let mut output = String::new();
    let mut style = SnapshotCellStyle::default();
    for col in 0..last.map_or(0, |last| last + 1) {
        let cell = cell_at(col);
        if cell
            .flags
            .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
        {
            continue;
        }
        let next = SnapshotCellStyle::from(cell);
        if next != style {
            if next.link != style.link {
                output.push_str(&snapshot_link_osc(next.link.as_deref()));
            }
            output.push_str(&snapshot_style_sgr(next.clone()));
            style = next;
        }
        if cell.c == '\0' || cell.c.is_control() {
            output.push(' ');
        } else {
            output.push(cell.c);
        }
        if let Some(zerowidth) = cell.zerowidth() {
            for ch in zerowidth.iter().filter(|ch| !ch.is_control()) {
                output.push(*ch);
            }
        }
    }
    if style.link.is_some() {
        output.push_str(&snapshot_link_osc(None));
    }
    if style != SnapshotCellStyle::default() {
        output.push_str("\x1b[0m");
    }
    output
}

fn terminal_snapshot_data(
    cols: usize,
    rows: usize,
    cells: &[TerminalScreenCellSnapshot],
    cursor: &TerminalScreenCursorSnapshot,
    cursor_in_viewport: bool,
) -> String {
    let mut rows_cells = vec![vec![None; cols]; rows];
    for cell in cells {
        if cell.row < 0 || cell.row as usize >= rows || cell.col >= cols {
            continue;
        }
        rows_cells[cell.row as usize][cell.col] = Some(SnapshotScreenCell {
            text: cell.text.clone(),
            width: cell.width,
            style: SnapshotCellStyle::from(cell),
        });
    }

    let mut output = String::new();
    output.push_str("\x1b[?25l\x1b[0m\x1b[H\x1b[2J");
    let mut current_style = SnapshotCellStyle::default();
    for (row_index, row_cells) in rows_cells.iter().enumerate() {
        let Some(last_col) = row_cells.iter().rposition(|cell| {
            cell.as_ref()
                .map(|cell| {
                    !cell.text.trim().is_empty() || cell.style != SnapshotCellStyle::default()
                })
                .unwrap_or(false)
        }) else {
            continue;
        };
        output.push_str(&format!("\x1b[{};1H", row_index + 1));
        let mut col = 0;
        while col <= last_col {
            match &row_cells[col] {
                Some(cell) => {
                    if cell.style != current_style {
                        if cell.style.link != current_style.link {
                            output.push_str(&snapshot_link_osc(cell.style.link.as_deref()));
                        }
                        output.push_str(&snapshot_style_sgr(cell.style.clone()));
                        current_style = cell.style.clone();
                    }
                    if cell.text.is_empty() {
                        // Background-only cells (BCE-erased panel bands)
                        // must still advance the cursor and paint their
                        // background on the receiving screen.
                        for _ in 0..cell.width.max(1) {
                            output.push(' ');
                        }
                    } else {
                        output.push_str(&terminal_snapshot_text(&cell.text));
                    }
                    col += cell.width;
                }
                None => {
                    // Gap cells have no recorded style; reset to default so
                    // the space does not paint a lingering band background.
                    if current_style != SnapshotCellStyle::default() {
                        if current_style.link.is_some() {
                            output.push_str(&snapshot_link_osc(None));
                        }
                        output.push_str("\x1b[0m");
                        current_style = SnapshotCellStyle::default();
                    }
                    output.push(' ');
                    col += 1;
                }
            }
        }
    }
    if current_style != SnapshotCellStyle::default() {
        if current_style.link.is_some() {
            output.push_str(&snapshot_link_osc(None));
        }
        output.push_str("\x1b[0m");
    }
    // Visibility is independent of position; subsequent live output may
    // move or erase relative to a hidden cursor.
    if cursor_in_viewport {
        output.push_str(&format!("\x1b[{};{}H", cursor.row + 1, cursor.col + 1));
    }
    if cursor.visible {
        output.push_str("\x1b[?25h");
    }
    output
}

/// OSC 8 open/close for keyframe re-encoding; alacritty regenerates the link
/// id, so only the URI needs carrying.
fn snapshot_link_osc(uri: Option<&str>) -> String {
    format!("\x1b]8;;{}\x1b\\", uri.unwrap_or(""))
}

fn terminal_snapshot_text(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect()
}

fn snapshot_style_sgr(style: SnapshotCellStyle) -> String {
    let mut codes = vec!["0".to_string()];
    if style.bold {
        codes.push("1".to_string());
    }
    if style.dim {
        codes.push("2".to_string());
    }
    if style.italic {
        codes.push("3".to_string());
    }
    match style.underline {
        TerminalScreenUnderline::None => {}
        TerminalScreenUnderline::Single => codes.push("4".to_string()),
        TerminalScreenUnderline::Double => codes.push("4:2".to_string()),
        TerminalScreenUnderline::Curly => codes.push("4:3".to_string()),
        TerminalScreenUnderline::Dotted => codes.push("4:4".to_string()),
        TerminalScreenUnderline::Dashed => codes.push("4:5".to_string()),
    }
    if style.inverse {
        codes.push("7".to_string());
    }
    if style.hidden {
        codes.push("8".to_string());
    }
    if style.strikeout {
        codes.push("9".to_string());
    }
    snapshot_color_sgr(&style.fg, false, &mut codes);
    snapshot_color_sgr(&style.bg, true, &mut codes);
    // SGR 58: underline color override (colors reset to default via the
    // leading 0, so it only needs emitting when set).
    match &style.underline_color {
        Some(TerminalScreenColor::Rgb { r, g, b }) => {
            codes.push("58".to_string());
            codes.push("2".to_string());
            codes.push(r.to_string());
            codes.push(g.to_string());
            codes.push(b.to_string());
        }
        Some(TerminalScreenColor::Indexed { index }) => {
            codes.push("58".to_string());
            codes.push("5".to_string());
            codes.push(index.to_string());
        }
        _ => {}
    }
    format!("\x1b[{}m", codes.join(";"))
}

fn snapshot_color_sgr(color: &TerminalScreenColor, background: bool, codes: &mut Vec<String>) {
    match color {
        TerminalScreenColor::Default | TerminalScreenColor::Named { .. } => {
            codes.push(if background { "49" } else { "39" }.to_string());
        }
        TerminalScreenColor::Rgb { r, g, b } => {
            codes.push(if background { "48" } else { "38" }.to_string());
            codes.push("2".to_string());
            codes.push(r.to_string());
            codes.push(g.to_string());
            codes.push(b.to_string());
        }
        TerminalScreenColor::Indexed { index } => {
            codes.push(if background { "48" } else { "38" }.to_string());
            codes.push("5".to_string());
            codes.push(index.to_string());
        }
    }
}

/// Stack overscan snapshots (content above and below the viewport) around
/// the viewport snapshot, producing one taller snapshot whose top
/// `margin_rows` rows and bottom `margin_rows_below` rows are pre-rendered
/// context for smooth remote scrolling. The below-peek, when present, is a
/// snapshot taken at `viewport.display_offset.saturating_sub(viewport.rows)`.
pub fn stack_scrolled_snapshots(
    above: &TerminalScreenSnapshot,
    viewport: &TerminalScreenSnapshot,
    below: Option<&TerminalScreenSnapshot>,
) -> TerminalScreenSnapshot {
    // Rows of `above` that sit strictly above the viewport top. When the
    // above-peek was clamped at the top of history, only the non-overlapping
    // prefix is context.
    let margin = above
        .display_offset
        .saturating_sub(viewport.display_offset)
        .min(above.rows);
    // Rows of `below` that sit strictly below the viewport bottom; 0 when
    // the viewport is already at the live bottom.
    let margin_below = below
        .map(|below| {
            viewport
                .display_offset
                .saturating_sub(below.display_offset)
                .min(below.rows)
        })
        .unwrap_or(0);
    if margin == 0 && margin_below == 0 {
        return viewport.clone();
    }
    let rows = margin + viewport.rows + margin_below;
    let mut cells = Vec::with_capacity(
        above.cells.len() + viewport.cells.len() + below.map_or(0, |below| below.cells.len()),
    );
    let above_skip = above.rows - margin;
    for cell in &above.cells {
        let row = cell.row - above_skip as i32;
        if row < 0 {
            continue;
        }
        let mut cell = cell.clone();
        cell.row = row;
        cells.push(cell);
    }
    for cell in &viewport.cells {
        let mut cell = cell.clone();
        cell.row += margin as i32;
        cells.push(cell);
    }
    if margin_below > 0 {
        // The unique below rows are the below-peek's last `margin_below`
        // rows; everything before them overlaps the viewport.
        let below = below.expect("margin_below > 0 implies below snapshot");
        let below_skip = below.rows - margin_below;
        let base = (margin + viewport.rows) as i32;
        for cell in &below.cells {
            let row = cell.row - below_skip as i32;
            if row < 0 {
                continue;
            }
            let mut cell = cell.clone();
            cell.row = base + row;
            cells.push(cell);
        }
    }
    let mut cursor = viewport.cursor.clone();
    cursor.row += margin;
    let mut data = terminal_keyframe_mode_prefix(&viewport.input_mode);
    data.push_str(&terminal_snapshot_data(
        viewport.cols,
        rows,
        &cells,
        &cursor,
        cursor.visible || viewport.display_offset == 0,
    ));
    let wrapped_rows = if above.wrapped_rows.len() >= above.rows
        && viewport.wrapped_rows.len() >= viewport.rows
        && below.is_none_or(|below| below.wrapped_rows.len() >= below.rows)
    {
        let mut wrapped_rows = above.wrapped_rows[above_skip..above.rows].to_vec();
        wrapped_rows.extend_from_slice(&viewport.wrapped_rows[..viewport.rows]);
        if margin_below > 0 {
            let below = below.expect("margin_below > 0 implies below snapshot");
            wrapped_rows.extend_from_slice(&below.wrapped_rows[below.rows - margin_below..]);
        }
        wrapped_rows
    } else {
        Vec::new()
    };
    TerminalScreenSnapshot {
        data,
        cols: viewport.cols,
        rows,
        total_lines: viewport.total_lines,
        display_offset: viewport.display_offset,
        margin_rows: margin,
        margin_rows_below: margin_below,
        scroll_pixel_offset: viewport.scroll_pixel_offset,
        application_cursor: viewport.application_cursor,
        input_mode: viewport.input_mode,
        title: viewport.title.clone(),
        wrapped_rows,
        prompt_marks: viewport.prompt_marks.clone(),
        images: Vec::new(),
        cells,
        cursor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_integrity_distinguishes_identical_retained_windows() {
        let mut complete = HeadlessTerminalScreen::new(20, 4, 100);
        let mut shifted = HeadlessTerminalScreen::new(20, 4, 20);
        complete.process(b"RPT\r\n".repeat(23).as_slice());
        shifted.process(b"RPT\r\n".repeat(63).as_slice());
        let a = complete
            .baseline_snapshot_request(8192, 100, None)
            .snapshot_with_integrity();
        let b = shifted
            .baseline_snapshot_request(8192, 100, None)
            .snapshot_with_integrity();
        assert_eq!(
            a.history.as_ref().unwrap().data,
            b.history.as_ref().unwrap().data
        );
        assert_eq!(a.snapshot, b.snapshot);
        assert!(a.primary_origin_complete);
        assert!(!b.primary_origin_complete);
        shifted.set_scrollback(100);
        assert!(
            !shifted
                .baseline_snapshot_request(8192, 100, None)
                .snapshot_with_integrity()
                .primary_origin_complete
        );
    }

    #[test]
    fn paired_baseline_captures_the_hidden_primary_without_replaying_raw_output() {
        let mut host = HeadlessTerminalScreen::new(32, 5, 100);
        host.process(b"start\r\n\x1b]2;private-title\x07");
        host.resize(30, 4);
        let sample = |view: &HeadlessTerminalScreen| {
            view.paired_baseline_request(20000, 100)
                .snapshot_with_integrity()
        };
        let before = sample(&host);
        let epoch = before.retained_generation.unwrap();
        assert!(!before.primary_origin_complete);
        host.process(b"\x1b[?1049h\x1b[HALT\x1b[?996n");
        let saved = sample(&host);
        assert_eq!(saved.retained_generation, Some(epoch));
        assert!(saved.snapshot.input_mode.alternate_screen);
        let history = saved.history.unwrap();
        assert!(history.data.contains("start"));
        assert!(!history.data.contains("private-title") && !history.data.contains("996n"));
        let mut model = HeadlessTerminalScreen::new(30, 4, 100);
        model.rebuild_from_baseline(
            history.data.as_bytes(),
            saved.snapshot.data.as_bytes(),
            &saved.snapshot.wrapped_rows,
        );
        assert_eq!(model.snapshot().cells, saved.snapshot.cells);
        for screen in [&mut host, &mut model] {
            screen.process(b"\x1b[?1049l!");
        }
        assert_eq!(model.snapshot().cells, host.snapshot().cells);
        assert_eq!(sample(&host).retained_generation, Some(epoch));
        host.resize(35, 5);
        assert_eq!(sample(&host).snapshot.cols, 35);
        host.resize(30, 4);
        assert_ne!(sample(&host).retained_generation, Some(epoch));
        host.process(b"\x1b[3J");
        assert_eq!(sample(&host).retained_generation, None);
    }

    #[test]
    fn paired_retention_rotation_never_reuses_the_old_row_origin() {
        let mut screen = HeadlessTerminalScreen::new(20, 4, 1000);
        let sample = |view: &HeadlessTerminalScreen| {
            view.paired_baseline_request(200000, 2000)
                .snapshot_with_integrity()
        };
        screen.process(&b"RPT\r\n".repeat(600));
        let epoch = sample(&screen).retained_generation.unwrap();
        screen.set_scrollback(500);
        assert!(sample(&screen).retained_generation.is_none());
        screen.set_scrollback(1000);
        let retained = sample(&screen);
        assert!(!retained.primary_origin_complete);
        assert!(retained.retained_generation.unwrap() > epoch);
        assert!(retained.history.unwrap().data.contains("RPT"));
    }

    #[test]
    fn history_integrity_idle_shrink_hidden_primary_and_clear() {
        let mut screen = HeadlessTerminalScreen::new(20, 4, 2000);
        screen.process(b"old\r\n".repeat(600).as_slice());
        let sample = |s: &HeadlessTerminalScreen| {
            s.baseline_snapshot_request(200000, 2000, None)
                .snapshot_with_integrity()
        };
        assert!(sample(&screen).primary_origin_complete);
        screen.set_scrollback(1000);
        assert!(sample(&screen).primary_origin_complete);
        screen.process(b"\x1b[?1049h\x1b[HALT\x1b[3J");
        let alt = sample(&screen);
        assert!(alt.primary_origin_complete);
        assert!(alt.history.is_none());
        screen.set_scrollback(500);
        assert!(!sample(&screen).primary_origin_complete);
        assert_eq!(screen.primary_history().unwrap().1.len(), 500);
        screen.set_scrollback(2000);
        screen.process(b"\x1b[?1049l");
        assert!(!sample(&screen).primary_origin_complete);
        assert_eq!(screen.primary_history().unwrap().1.len(), 500);
        screen.clear();
        assert!(!sample(&screen).primary_origin_complete);
    }

    #[test]
    fn history_integrity_invalidation_is_sticky_for_clear_and_reflow() {
        for action in 0..5 {
            let mut screen = HeadlessTerminalScreen::new(8, 4, 100);
            screen.process(b"abcdefghijk\r\n".repeat(8).as_slice());
            let sample = |s: &HeadlessTerminalScreen| {
                s.baseline_snapshot_request(8192, 100, None)
                    .snapshot_with_integrity()
            };
            assert!(sample(&screen).primary_origin_complete);
            screen.resize(8, 4);
            assert!(sample(&screen).primary_origin_complete);
            let before_action = screen.baseline_snapshot_request(8192, 100, None);
            match action {
                0 => screen.clear(),
                1 => screen.clear_keep_prompt(),
                2 => {
                    screen.process(b"\x1b[");
                    screen.process(b"3J");
                }
                3 => {
                    screen.process(b"\x1b[?1049h");
                    screen.resize(5, 3);
                    screen.process(b"\x1b[?1049l");
                }
                _ => screen.process(b"\x1b[?1049h\x1bc"),
            }
            let earlier = before_action.snapshot_with_integrity();
            assert!(earlier.primary_origin_complete);
            assert_eq!((earlier.snapshot.cols, earlier.snapshot.rows), (8, 4));
            assert!(earlier.history.unwrap().data.contains("abcdefgh"));
            assert!(!sample(&screen).primary_origin_complete, "action {action}");
            screen.process(b"\x1b[?1049h\x1b[?1049lnew\r\n");
            assert!(!sample(&screen).primary_origin_complete);
        }
    }

    #[test]
    fn history_integrity_export_limits_are_independent_of_grid_origin() {
        let mut screen = HeadlessTerminalScreen::new(8, 4, 100);
        screen.process("\x1b]8;;https://example.com\x1b\\\x1b[31m中文e\u{301}abcdefghijk\x1b[0m\x1b]8;;\x1b\\\r\n".repeat(8).as_bytes());
        let sample = |chars, lines| {
            screen
                .baseline_snapshot_request(chars, lines, None)
                .snapshot_with_integrity()
        };
        let full = sample(8192, 100);
        let data = full.history.unwrap();
        assert!(!data.line_limit_truncated && !data.char_limit_truncated);
        assert!(full.primary_origin_complete);
        assert_eq!(
            data.data,
            screen
                .baseline_snapshot_request(8192, 100, None)
                .snapshot()
                .0
                .unwrap()
        );
        for (chars, lines, line_cut, char_cut) in [
            (8192, 4, true, false),
            (30, 100, false, true),
            (30, 4, true, true),
            (0, 100, false, true),
            (8192, 0, true, false),
            (0, 0, true, true),
            (0, i32::MAX as usize + 1, false, true),
            (data.data.chars().count(), 100, false, false),
        ] {
            let limited = sample(chars, lines);
            let export = limited.history.unwrap();
            assert_eq!(
                (export.line_limit_truncated, export.char_limit_truncated),
                (line_cut, char_cut),
                "budget {chars}/{lines}"
            );
            assert!(limited.primary_origin_complete);
            assert_eq!(
                export.data,
                screen
                    .baseline_snapshot_request(chars, lines, None)
                    .snapshot()
                    .0
                    .unwrap()
            );
            assert_eq!(limited.snapshot, full.snapshot);
        }
    }

    #[test]
    fn history_integrity_observes_parser_scrolls_before_alt_transition() {
        // Each operation can move the oldest retained row out of the grid.
        for (initial, scroll) in [
            ("old\r\n\r\n\r\n", "\n\n\n"),
            ("old\r\n\r\n\r\n", "\x1b[4S"),
            ("old\r\n\r\n\r\n", "\x1b[H\x1b[4M"),
            ("old\r\n\r\n\r\n", "abcdefghijklmnopqrstuvwxyz"),
            ("old\r\nline2\r\nline3\r\nlast", "\x1b[2J"),
        ] {
            let mut screen = HeadlessTerminalScreen::new(8, 4, 2);
            let sample = |s: &HeadlessTerminalScreen| {
                s.baseline_snapshot_request(8192, 100, None)
                    .snapshot_with_integrity()
            };
            screen.process(initial.as_bytes());
            assert!(sample(&screen).primary_origin_complete);
            screen.process(format!("{scroll}\x1b[?1049h").as_bytes());
            let alt = sample(&screen);
            assert!(alt.snapshot.input_mode.alternate_screen);
            assert!(alt.history.is_none());
            assert!(!alt.primary_origin_complete, "scroll {scroll:?}");
            screen.process(b"\x1b[?1049l");
            assert!(!sample(&screen).primary_origin_complete);
        }
    }

    #[test]
    fn history_integrity_conservative_capacity_and_normal_shrink() {
        let mut screen = HeadlessTerminalScreen::new(20, 4, 2);
        let sample = |s: &HeadlessTerminalScreen| {
            s.baseline_snapshot_request(8192, 100, None)
                .snapshot_with_integrity()
        };
        screen.process(b"BASE\r\nA\r\nB\r\nC\r\n");
        assert!(sample(&screen).primary_origin_complete);
        screen.process(b"D\r\n");
        let full = sample(&screen);
        assert!(full.history.unwrap().data.contains("BASE"));
        // Exact fill is deliberately not a proof that no row was evicted.
        assert!(!full.primary_origin_complete);
        screen.process(b"E\r\n");
        assert!(!sample(&screen).history.unwrap().data.contains("BASE"));
        screen.set_scrollback(100);
        assert!(!sample(&screen).primary_origin_complete);

        let mut screen = HeadlessTerminalScreen::new(20, 4, 100);
        screen.process(b"old\r\n".repeat(12).as_slice());
        assert!(sample(&screen).primary_origin_complete);
        screen.set_scrollback(9);
        assert!(sample(&screen).primary_origin_complete);
        screen.set_scrollback(8);
        assert!(!sample(&screen).primary_origin_complete);
        screen.set_scrollback(2000);
        assert!(!sample(&screen).primary_origin_complete);
        assert_eq!(screen.primary_history().unwrap().1.len(), 8);

        let mut no_history = HeadlessTerminalScreen::new(20, 4, 0);
        assert!(sample(&no_history).primary_origin_complete);
        no_history.process(b"old\r\n".repeat(5).as_slice());
        assert!(!sample(&no_history).primary_origin_complete);
    }

    #[test]
    fn history_integrity_alt_edits_do_not_discard_primary_proof() {
        let mut screen = HeadlessTerminalScreen::new(8, 4, 100);
        screen.process(b"old\r\n".repeat(10).as_slice());
        let sample = |s: &HeadlessTerminalScreen| {
            s.baseline_snapshot_request(8192, 100, None)
                .snapshot_with_integrity()
        };
        let before = screen.primary_history();
        screen.process(b"\x1b[?1049h\x1b[HALT\r\n".repeat(30).as_slice());
        screen.clear_keep_prompt();
        screen.process(b"\x1b[2J\x1b[3J");
        assert!(sample(&screen).primary_origin_complete);
        assert_eq!(screen.primary_history(), before);
        screen.process(b"\x1b[?1049l");
        assert!(sample(&screen).primary_origin_complete);
        assert_eq!(screen.primary_history(), before);
        screen.resize(5, 4);
        assert!(!sample(&screen).primary_origin_complete);
    }

    #[test]
    fn legacy_screen_snapshot_baseline_and_responder_contract() {
        let replies = Arc::new(std::sync::Mutex::new(Vec::new()));
        let captured = replies.clone();
        let mut screen = HeadlessTerminalScreen::new_with_responder(
            5,
            2,
            20,
            Some(Arc::new(move |bytes| {
                captured.lock().unwrap().extend_from_slice(bytes)
            })),
        );
        screen.process(b"old\r\n\x1b]13");
        screen.process(b"3;A\x07\x1b[31mhi\x1b[0m\r\n");
        screen.process_replay(b"ok\x1b]2;demo\x07\x1b[6n");
        screen.process(b"\x1b[6n");
        let (history, snapshot) = screen.baseline_snapshot_request(1024, 20, None).snapshot();
        let actual = serde_json::to_value(&(history, snapshot, &*replies.lock().unwrap())).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/phase1_legacy_screen.json"))
                .unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn redraws_current_screen_after_clear_and_cursor_moves() {
        fixture_redraws_current_screen_after_clear_and_cursor_moves(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_redraws_current_screen_after_clear_and_cursor_moves() {
        fixture_redraws_current_screen_after_clear_and_cursor_moves(super::ghostty_core_tests::ghostty);
    }

    fn fixture_redraws_current_screen_after_clear_and_cursor_moves(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"old line\n\x1b[2J\x1b[Htop\x1b[3;5Hbottom");

        let snapshot = screen.snapshot();

        assert_eq!(snapshot.cols, 20);
        assert_eq!(snapshot.rows, 4);
        assert!(snapshot.data.contains("top"));
        assert!(snapshot.data.contains("bottom"));
        assert!(!snapshot.data.contains("old line"));
        assert!(snapshot.cells.iter().any(|cell| cell.text == "t"));
    }

    #[test]
    fn captures_osc_title_into_snapshot() {
        fixture_captures_osc_title_into_snapshot(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_captures_osc_title_into_snapshot() {
        fixture_captures_osc_title_into_snapshot(super::ghostty_core_tests::ghostty);
    }

    fn fixture_captures_osc_title_into_snapshot(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        assert_eq!(screen.snapshot().title, None);

        screen.process(b"\x1b]2;dartvm\x07hello");
        assert_eq!(screen.snapshot().title.as_deref(), Some("dartvm"));

        // Replayed history applies titles too (restore path).
        screen.process_replay(b"\x1b]0;zsh\x07");
        assert_eq!(screen.snapshot().title.as_deref(), Some("zsh"));
    }

    #[test]
    fn extended_underlines_carry_style_and_color_through_keyframe() {
        fixture_extended_underlines_carry_style_and_color_through_keyframe(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_extended_underlines_carry_style_and_color_through_keyframe() {
        fixture_extended_underlines_carry_style_and_color_through_keyframe(super::ghostty_core_tests::ghostty);
    }

    fn fixture_extended_underlines_carry_style_and_color_through_keyframe(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"\x1b[4:3m\x1b[58;2;255;0;10mcurly\x1b[0m \x1b[4:2mdd\x1b[0m \x1b[4:5;58;5;9mda\x1b[0m");
        let snap = screen.snapshot();

        let cell = |ch: &str| {
            snap.cells
                .iter()
                .find(|cell| cell.text == ch)
                .unwrap_or_else(|| panic!("cell {ch:?} missing"))
        };
        assert_eq!(cell("c").underline, TerminalScreenUnderline::Curly);
        assert_eq!(
            cell("c").underline_color,
            Some(TerminalScreenColor::Rgb {
                r: 255,
                g: 0,
                b: 10
            })
        );
        assert_eq!(cell("d").underline, TerminalScreenUnderline::Double);
        assert_eq!(cell("d").underline_color, None);
        assert_eq!(cell("a").underline, TerminalScreenUnderline::Dashed);
        assert_eq!(
            cell("a").underline_color,
            Some(TerminalScreenColor::Indexed { index: 9 })
        );

        // The keyframe re-encodes 4:x / 58 so a replaying viewer restores them.
        let mut dst = new_screen(20, 4, 100);
        dst.process_replay(snap.data.as_bytes());
        let dst_snap = dst.snapshot();
        let dst_cell = dst_snap
            .cells
            .iter()
            .find(|cell| cell.text == "c")
            .expect("replayed cell");
        assert_eq!(dst_cell.underline, TerminalScreenUnderline::Curly);
        assert_eq!(
            dst_cell.underline_color,
            Some(TerminalScreenColor::Rgb {
                r: 255,
                g: 0,
                b: 10
            })
        );
    }

    #[test]
    fn osc8_hyperlinks_attach_to_cells_and_survive_keyframe() {
        fixture_osc8_hyperlinks_attach_to_cells_and_survive_keyframe(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_osc8_hyperlinks_attach_to_cells_and_survive_keyframe() {
        fixture_osc8_hyperlinks_attach_to_cells_and_survive_keyframe(super::ghostty_core_tests::ghostty);
    }

    fn fixture_osc8_hyperlinks_attach_to_cells_and_survive_keyframe(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(40, 4, 100);
        screen.process(b"\x1b]8;;https://example.com\x1b\\docs\x1b]8;;\x1b\\ plain");
        let snap = screen.snapshot();
        let linked = snap.cells.iter().find(|cell| cell.text == "d").unwrap();
        assert_eq!(linked.link.as_deref(), Some("https://example.com"));
        let plain = snap.cells.iter().find(|cell| cell.text == "p").unwrap();
        assert_eq!(plain.link, None);

        let mut dst = new_screen(40, 4, 100);
        dst.process_replay(snap.data.as_bytes());
        let dst_snap = dst.snapshot();
        let linked = dst_snap.cells.iter().find(|cell| cell.text == "d").unwrap();
        assert_eq!(linked.link.as_deref(), Some("https://example.com"));
        let plain = dst_snap.cells.iter().find(|cell| cell.text == "p").unwrap();
        assert_eq!(plain.link, None);
    }

    #[test]
    fn osc8_hyperlinks_preserve_ampersands_in_targets_and_keyframes() {
        fixture_osc8_hyperlinks_preserve_ampersands_in_targets_and_keyframes(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_osc8_hyperlinks_preserve_ampersands_in_targets_and_keyframes() {
        fixture_osc8_hyperlinks_preserve_ampersands_in_targets_and_keyframes(super::ghostty_core_tests::ghostty);
    }

    fn fixture_osc8_hyperlinks_preserve_ampersands_in_targets_and_keyframes(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let urls = [
            concat!(
                "http://127.0.0.1:61999/#code=",
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "&worktree=11111111-2222-3333-4444-555555555555",
                "&task=aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"
            ),
            "https://example.com/a&b?first=1&second=2#one=1&two=2",
            "https://example.com/~_.+;=-/?first=a%26b&second=2#one=~_.+;=-/?&two=2",
        ];
        for url in urls {
            for terminator in ["\x07", "\x1b\\"] {
                let mut screen = new_screen(40, 4, 100);
                let output = format!("\x1b]8;;{url}{terminator}docs\x1b]8;;{terminator} plain");
                screen.process(output.as_bytes());
                let snapshot = screen.snapshot();
                let mut replay = new_screen(40, 4, 100);
                replay.process_replay(snapshot.data.as_bytes());
                let replay_snapshot = replay.snapshot();

                for snapshot in [&snapshot, &replay_snapshot] {
                    for (col, ch) in "docs".chars().enumerate() {
                        let cell = snapshot.cells.iter().find(|cell| cell.col == col).unwrap();
                        assert_eq!(cell.text, ch.to_string());
                        assert_eq!(cell.link.as_deref(), Some(url));
                    }
                    let plain = snapshot.cells.iter().find(|cell| cell.text == "p").unwrap();
                    assert_eq!(plain.link, None);
                }
            }
        }
    }

    #[test]
    fn baseline_rebuild_does_not_emit_historical_transient_events() {
        fixture_baseline_rebuild_does_not_emit_historical_transient_events(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_baseline_rebuild_does_not_emit_historical_transient_events() {
        fixture_baseline_rebuild_does_not_emit_historical_transient_events(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_baseline_rebuild_does_not_emit_historical_transient_events(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let stored = Arc::new(std::sync::Mutex::new(Vec::<TerminalScreenEvent>::new()));
        let sink_stored = stored.clone();
        let mut screen = make(20, 4, 100, None);
        screen.set_event_sink(Arc::new(move |event: TerminalScreenEvent| {
            sink_stored.lock().unwrap().push(event);
        }));
        screen.rebuild_from_baseline(b"history\x1b]52;c;aWdub3Jl\x07\x07", b"\x1b[?1049l\x1b[2Jcurrent\x07", &[]);
        let snapshot = screen.snapshot();
        assert!(snapshot.cells.iter().map(|cell| cell.text.as_str()).collect::<String>().contains("current"));
        assert!(stored.lock().unwrap().is_empty());
        screen.process(b"\x07");
        let _ = screen.snapshot();
        assert_eq!(*stored.lock().unwrap(), vec![TerminalScreenEvent::Bell]);
    }

    #[test]
    fn engine_events_reach_sink_only_for_live_output() {
        fixture_engine_events_reach_sink_only_for_live_output(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_engine_events_reach_sink_only_for_live_output() {
        fixture_engine_events_reach_sink_only_for_live_output(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_engine_events_reach_sink_only_for_live_output(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let stored = Arc::new(std::sync::Mutex::new(Vec::<TerminalScreenEvent>::new()));
        let sink_stored = stored.clone();
        let mut screen = make(20, 4, 100, None);
        screen.set_event_sink(Arc::new(move |event: TerminalScreenEvent| {
            sink_stored.lock().unwrap().push(event);
        }));
        screen.process(b"\x1b]52;c;aGVsbG8=\x07"); // OSC 52 "hello"
        screen.process(b"ding\x07"); // BEL
        screen.process_replay(b"\x1b]52;c;aWdub3Jl\x07\x07"); // replayed history: ignored
        let _ = screen.snapshot(); // worker barrier
        assert_eq!(
            *stored.lock().unwrap(),
            vec![
                TerminalScreenEvent::ClipboardStore("hello".to_string()),
                TerminalScreenEvent::Bell,
            ]
        );
    }

    #[test]
    fn kitty_keyboard_flags_surface_in_input_mode_and_keyframe() {
        fixture_kitty_keyboard_flags_surface_in_input_mode_and_keyframe(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_kitty_keyboard_flags_surface_in_input_mode_and_keyframe() {
        fixture_kitty_keyboard_flags_surface_in_input_mode_and_keyframe(super::ghostty_core_tests::ghostty);
    }

    fn fixture_kitty_keyboard_flags_surface_in_input_mode_and_keyframe(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        assert_eq!(screen.snapshot().input_mode.kitty_flags, 0);

        screen.process(b"\x1b[>1u"); // push disambiguate
        let snap = screen.snapshot();
        assert_eq!(snap.input_mode.kitty_flags, 1);
        assert!(
            snap.data.contains("\x1b[=1;1u"),
            "keyframe should restore kitty flags, got: {:?}",
            &snap.data[..snap.data.len().min(80)]
        );

        screen.process(b"\x1b[<u"); // pop
        assert_eq!(screen.snapshot().input_mode.kitty_flags, 0);
    }

    #[test]
    fn osc133_prompt_marks_record_absolute_lines_across_chunks() {
        fixture_osc133_prompt_marks_record_absolute_lines_across_chunks(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_interception_osc133_prompt_marks_record_absolute_lines_across_chunks() {
        fixture_osc133_prompt_marks_record_absolute_lines_across_chunks(super::ghostty_core_tests::ghostty);
    }

    fn fixture_osc133_prompt_marks_record_absolute_lines_across_chunks(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 6, 100);
        screen.process(b"\x1b]133;A\x07$ first\r\nout\r\n");
        // Marker split across process calls must still be detected once.
        screen.process(b"\x1b]13");
        screen.process(b"3;A\x07$ second\r\n");
        let snap = screen.snapshot();
        assert_eq!(snap.prompt_marks, vec![0, 2]);

        // Scrolled history keeps marks in absolute coordinates.
        for _ in 0..10 {
            screen.process(b"line\r\n");
        }
        screen.process(b"\x1b]133;A\x07$ third");
        let snap = screen.snapshot();
        assert_eq!(snap.prompt_marks, vec![0, 2, 13]);
        assert!(snap.data.contains("third"));
    }

    #[test]
    fn osc1337_inline_images_anchor_to_grid_and_reserve_rows() {
        fixture_osc1337_inline_images_anchor_to_grid_and_reserve_rows(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_interception_osc1337_inline_images_anchor_to_grid_and_reserve_rows() {
        fixture_osc1337_inline_images_anchor_to_grid_and_reserve_rows(super::ghostty_core_tests::ghostty);
    }

    fn fixture_osc1337_inline_images_anchor_to_grid_and_reserve_rows(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        // 1x1 transparent PNG.
        const PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
        let mut screen = new_screen(20, 6, 100);
        screen.process(b"before\r\n");
        let sequence = format!("\x1b]1337;File=name=dGVzdA==;inline=1:{PNG_BASE64}\x07");
        // Split the sequence across feeds to exercise the capture carry.
        let (head, tail) = sequence.as_bytes().split_at(30);
        screen.process(head);
        screen.process(tail);
        screen.process(b"after");

        let snap = screen.snapshot();
        assert_eq!(snap.images.len(), 1);
        let image = &snap.images[0];
        assert_eq!(image.row, 1, "image anchors at the emitting cursor row");
        assert_eq!((image.cols, image.rows), (1, 1), "1x1 px fits one cell");
        assert!(!image.data.is_empty());
        // The reserved row moved the cursor below the image.
        let after = snap.cells.iter().find(|cell| cell.text == "a");
        assert_eq!(after.map(|cell| cell.row), Some(2));
        // The base64 payload never reached the grid.
        assert!(!snap.data.contains("iVBOR"));
    }

    #[test]
    fn kitty_graphics_images_overlay_without_reserving_rows() {
        fixture_kitty_graphics_images_overlay_without_reserving_rows(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_interception_kitty_graphics_images_overlay_without_reserving_rows() {
        fixture_kitty_graphics_images_overlay_without_reserving_rows(
            super::ghostty_core_tests::ghostty,
        );
    }

    fn fixture_kitty_graphics_images_overlay_without_reserving_rows(
        new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen,
    ) {
        const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
        let mut screen = new_screen(20, 6, 100);
        screen.process(b"before\r\n");
        let sequence = format!("\x1b_Ga=T,f=100,i=1;{PNG}\x1b\\");
        // Split across feeds to exercise the capture carry.
        let (head, tail) = sequence.as_bytes().split_at(12);
        screen.process(head);
        screen.process(tail);
        screen.process(b"after");

        let snap = screen.snapshot();
        assert_eq!(snap.images.len(), 1);
        let image = &snap.images[0];
        assert_eq!(image.row, 1, "image anchors at the emitting cursor row");
        assert_eq!((image.cols, image.rows), (1, 1));
        assert_eq!(image.fit, TerminalImageFit::Pixel);
        assert!(image.id >= (1 << 32), "kitty ids stay disjoint from OSC 1337");
        // Kitty placements overlay the grid: no rows are reserved, so the
        // following text stays on the emitting row.
        let after = snap.cells.iter().find(|cell| cell.text == "a");
        assert_eq!(after.map(|cell| cell.row), Some(1));
        // The base64 payload never reached the grid.
        assert!(!snap.data.contains("iVBOR"));

        // Non-direct media never opens anything and stores nothing.
        screen.process(format!("\x1b_Ga=T,t=f,f=100,i=2;{PNG}\x1b\\").as_bytes());
        assert_eq!(screen.snapshot().images.len(), 1);

        screen.process(b"\x1b_Ga=d,d=a\x1b\\");
        assert!(screen.snapshot().images.is_empty());
    }

    #[test]
    fn alt_screen_keyframe_reconstructs_into_fresh_screen() {
        fixture_alt_screen_keyframe_reconstructs_into_fresh_screen(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_alt_screen_keyframe_reconstructs_into_fresh_screen() {
        fixture_alt_screen_keyframe_reconstructs_into_fresh_screen(super::ghostty_core_tests::ghostty);
    }

    fn fixture_alt_screen_keyframe_reconstructs_into_fresh_screen(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        // The desktop re-attach path (subscribe_output) replays a session's
        // screen keyframe to rebuild an alt-screen TUI. Verify the alacritty
        // keyframe round-trips: enter alt, paint, snapshot -> replay into a
        // fresh screen -> alt mode + content restored.
        let mut src = new_screen(20, 6, 100);
        src.process(b"\x1b[?1049h\x1b[H\x1b[2JCONVERSATION\r\nmore lines\x1b[6;1H> input box");
        let src_snap = src.snapshot();
        assert!(
            src_snap.input_mode.alternate_screen,
            "source should be in alt screen"
        );
        assert!(
            src_snap.data.contains("CONVERSATION"),
            "source keyframe should hold content"
        );

        let mut dst = new_screen(20, 6, 100);
        dst.process_replay(src_snap.data.as_bytes());
        let dst_snap = dst.snapshot();
        assert!(
            dst_snap.input_mode.alternate_screen,
            "reconstructed screen should be in alt screen"
        );
        assert!(
            dst_snap.data.contains("CONVERSATION"),
            "alt-screen content should survive keyframe reconstruction, got: {:?}",
            dst_snap.data
        );
        assert!(dst_snap.data.contains("input box"));
    }

    #[test]
    fn alt_screen_content_survives_resize_roundtrip() {
        fixture_alt_screen_content_survives_resize_roundtrip(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_alt_screen_content_survives_resize_roundtrip() {
        fixture_alt_screen_content_survives_resize_roundtrip(super::ghostty_core_tests::ghostty);
    }

    fn fixture_alt_screen_content_survives_resize_roundtrip(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        // Mobile claims (small grid) then desktop reclaims (large grid). The
        // alt-screen content must still be in the snapshot after the round-trip
        // (alacritty does not reflow the alt screen, but must not drop it).
        let mut screen = new_screen(40, 10, 100);
        screen.process(b"\x1b[?1049h\x1b[H\x1b[2J");
        screen.process(b"alpha\r\nbravo\r\ncharlie\x1b[10;1H> prompt");
        screen.resize(24, 20); // mobile-ish (narrow/tall)
        screen.resize(80, 10); // desktop reclaim
        let snap = screen.snapshot();
        assert!(snap.input_mode.alternate_screen);
        assert!(
            snap.data.contains("prompt"),
            "prompt line should survive resize round-trip, got: {:?}",
            snap.data
        );
    }

    #[test]
    fn resize_bursts_settle_on_final_dimensions() {
        fixture_resize_bursts_settle_on_final_dimensions(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_resize_bursts_settle_on_final_dimensions() {
        fixture_resize_bursts_settle_on_final_dimensions(super::ghostty_core_tests::ghostty);
    }

    fn fixture_resize_bursts_settle_on_final_dimensions(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"ready");
        for cols in [30usize, 40, 50, 60, 25] {
            screen.resize(cols, 10);
        }

        let snapshot = screen.snapshot();

        assert_eq!(snapshot.cols, 25);
        assert_eq!(snapshot.rows, 10);
        assert!(snapshot.data.contains("ready"));
    }

    #[test]
    fn keeps_resize_state() {
        fixture_keeps_resize_state(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_keeps_resize_state() {
        fixture_keeps_resize_state(super::ghostty_core_tests::ghostty);
    }

    fn fixture_keeps_resize_state(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.resize(30, 10);
        screen.process(b"ready");

        let snapshot = screen.snapshot();

        assert_eq!(snapshot.cols, 30);
        assert_eq!(snapshot.rows, 10);
        assert!(snapshot.data.contains("ready"));
    }

    #[test]
    fn preserves_wide_text_without_split_cells() {
        fixture_preserves_wide_text_without_split_cells(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_preserves_wide_text_without_split_cells() {
        fixture_preserves_wide_text_without_split_cells(super::ghostty_core_tests::ghostty);
    }

    fn fixture_preserves_wide_text_without_split_cells(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(40, 4, 100);
        screen.process("第 2003行 测 试 文 本".as_bytes());

        let snapshot = screen.snapshot();

        assert!(snapshot.data.contains("第 2003行 测 试 文 本"));
        assert!(
            snapshot
                .cells
                .iter()
                .any(|cell| cell.text == "第" && cell.width == 2)
        );
    }

    #[test]
    fn plain_cells_keep_default_colors_for_app_theme_resolution() {
        fixture_plain_cells_keep_default_colors_for_app_theme_resolution(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_plain_cells_keep_default_colors_for_app_theme_resolution() {
        fixture_plain_cells_keep_default_colors_for_app_theme_resolution(super::ghostty_core_tests::ghostty);
    }

    fn fixture_plain_cells_keep_default_colors_for_app_theme_resolution(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"theme");

        let snapshot = screen.snapshot();
        let cell = snapshot
            .cells
            .iter()
            .find(|cell| cell.text == "t")
            .expect("plain cell");

        assert_eq!(cell.fg, TerminalScreenColor::Default);
        assert_eq!(cell.bg, TerminalScreenColor::Default);
    }

    #[test]
    fn sgr_colors_remain_semantic_until_ui_palette_resolution() {
        fixture_sgr_colors_remain_semantic_until_ui_palette_resolution(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_sgr_colors_remain_semantic_until_ui_palette_resolution() {
        fixture_sgr_colors_remain_semantic_until_ui_palette_resolution(super::ghostty_core_tests::ghostty);
    }

    fn fixture_sgr_colors_remain_semantic_until_ui_palette_resolution(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"\x1b[31mred\x1b[0m \x1b[48;5;4mblue-bg");

        let snapshot = screen.snapshot();
        let red = snapshot
            .cells
            .iter()
            .find(|cell| cell.text == "r")
            .expect("red cell");
        let blue_bg = snapshot
            .cells
            .iter()
            .find(|cell| cell.text == "b")
            .expect("blue bg cell");

        assert_eq!(red.fg, TerminalScreenColor::Indexed { index: 1 });
        assert_eq!(red.bg, TerminalScreenColor::Default);
        assert_eq!(blue_bg.bg, TerminalScreenColor::Indexed { index: 4 });
    }

    #[test]
    fn scrolls_viewport_through_history() {
        fixture_scrolls_viewport_through_history(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_scrolls_viewport_through_history() {
        fixture_scrolls_viewport_through_history(super::ghostty_core_tests::ghostty);
    }

    fn fixture_scrolls_viewport_through_history(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix");
        assert_eq!(screen.snapshot().display_offset, 0);

        screen.scroll_lines(2);
        let scrolled = screen.snapshot();
        assert!(scrolled.display_offset > 0);
        assert!(scrolled.data.contains("two") || scrolled.data.contains("three"));
        assert!(scrolled.total_lines >= scrolled.rows + scrolled.display_offset);
        assert!(
            scrolled
                .cells
                .iter()
                .any(|cell| cell.row == 0 && !cell.text.trim().is_empty())
        );
        assert!(scrolled.cells.iter().all(|cell| cell.row >= 0));
        assert!(
            scrolled
                .cells
                .iter()
                .all(|cell| (cell.row as usize) < scrolled.rows)
        );

        screen.scroll_to_bottom();
        assert_eq!(screen.snapshot().display_offset, 0);
    }

    #[test]
    fn scroll_to_offset_targets_absolute_history_position() {
        fixture_scroll_to_offset_targets_absolute_history_position(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_scroll_to_offset_targets_absolute_history_position() {
        fixture_scroll_to_offset_targets_absolute_history_position(super::ghostty_core_tests::ghostty);
    }

    fn fixture_scroll_to_offset_targets_absolute_history_position(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight");

        screen.scroll_to_offset(3);
        assert_eq!(screen.snapshot().display_offset, 3);

        // Re-targeting the same offset is a no-op; a new target is exact
        // regardless of the current position.
        screen.scroll_to_offset(3);
        assert_eq!(screen.snapshot().display_offset, 3);
        screen.scroll_to_offset(1);
        assert_eq!(screen.snapshot().display_offset, 1);
        screen.scroll_to_offset(0);
        assert_eq!(screen.snapshot().display_offset, 0);
    }

    #[test]
    fn clear_keep_prompt_moves_cursor_row_to_top_and_drops_history() {
        fixture_clear_keep_prompt_moves_cursor_row_to_top_and_drops_history(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_clear_keep_prompt_moves_cursor_row_to_top_and_drops_history() {
        fixture_clear_keep_prompt_moves_cursor_row_to_top_and_drops_history(super::ghostty_core_tests::ghostty);
    }

    fn fixture_clear_keep_prompt_moves_cursor_row_to_top_and_drops_history(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nprompt$ ");

        screen.clear_keep_prompt();
        let snapshot = screen.snapshot();

        assert_eq!(snapshot.display_offset, 0);
        assert_eq!(snapshot.total_lines, 4, "scrollback must be dropped");
        assert_eq!(snapshot.cursor.row, 0);
        assert_eq!(snapshot.cursor.col, "prompt$ ".len());
        let top_row: String = snapshot
            .cells
            .iter()
            .filter(|cell| cell.row == 0)
            .map(|cell| cell.text.as_str())
            .collect();
        assert!(
            top_row.starts_with("prompt$"),
            "prompt row must survive at the top: {top_row:?}"
        );
        assert!(
            snapshot
                .cells
                .iter()
                .all(|cell| cell.row == 0 || cell.text.trim().is_empty()),
            "rows below the prompt must be blank"
        );
    }

    #[test]
    fn pty_responder_answers_cursor_position_and_mode_queries() {
        fixture_pty_responder_answers_cursor_position_and_mode_queries(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_pty_responder_answers_cursor_position_and_mode_queries() {
        fixture_pty_responder_answers_cursor_position_and_mode_queries(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_pty_responder_answers_cursor_position_and_mode_queries(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let replies = Arc::new(parking_lot_free_buffer::Buffer::default());
        let responder: TerminalPtyResponder = {
            let replies = replies.clone();
            Arc::new(move |bytes: &[u8]| replies.push(bytes))
        };
        let mut screen = make(20, 4, 100, Some(responder));

        // CPR (CSI 6n), DECRQM for bracketed paste, DA1 (CSI c).
        screen.process(b"hi\x1b[6n\x1b[?2004$p\x1b[c");
        // Synchronize on the worker queue before reading replies.
        let _ = screen.snapshot();

        let replies = replies.take();
        let text = String::from_utf8_lossy(&replies);
        assert!(text.contains("\x1b[1;3R"), "missing CPR reply: {text:?}");
        assert!(
            text.contains("\x1b[?2004;2$y"),
            "missing DECRQM reply: {text:?}"
        );
        assert!(text.contains("\x1b[?6c"), "missing DA1 reply: {text:?}");
    }

    #[test]
    fn replayed_history_does_not_answer_stale_queries() {
        fixture_replayed_history_does_not_answer_stale_queries(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_replayed_history_does_not_answer_stale_queries() {
        fixture_replayed_history_does_not_answer_stale_queries(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_replayed_history_does_not_answer_stale_queries(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let replies = Arc::new(parking_lot_free_buffer::Buffer::default());
        let responder: TerminalPtyResponder = {
            let replies = replies.clone();
            Arc::new(move |bytes: &[u8]| replies.push(bytes))
        };
        let mut screen = make(20, 4, 100, Some(responder));

        // Recorded output containing a stale CPR query must not reply...
        screen.process_replay(b"restored\x1b[6n");
        let _ = screen.snapshot();
        assert!(replies.take().is_empty());

        // ...while live queries afterwards still do.
        screen.process(b"\x1b[6n");
        let _ = screen.snapshot();
        assert!(!replies.take().is_empty());
    }

    #[test]
    fn configured_colors_answer_dynamic_color_queries() {
        fixture_configured_colors_answer_dynamic_color_queries(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_configured_colors_answer_dynamic_color_queries() {
        fixture_configured_colors_answer_dynamic_color_queries(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_configured_colors_answer_dynamic_color_queries(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let replies = Arc::new(parking_lot_free_buffer::Buffer::default());
        let responder: TerminalPtyResponder = {
            let replies = replies.clone();
            Arc::new(move |bytes: &[u8]| replies.push(bytes))
        };
        let mut screen = make(20, 4, 100, Some(responder));
        screen.set_query_colors(Some(TerminalQueryColors {
            foreground: (0x2a, 0x31, 0x40),
            background: (0xfa, 0xfb, 0xfc),
        }));

        screen.process(b"\x1b]10;?\x07\x1b]11;?\x1b\\");
        let _ = screen.snapshot();
        screen.clear();
        screen.process(b"\x1b]10;?\x07\x1b]11;?\x1b\\");
        let _ = screen.snapshot();

        let replies = String::from_utf8(replies.take()).unwrap();
        assert_eq!(replies.matches("\x1b]10;rgb:2a2a/3131/4040\x07").count(), 2);
        assert_eq!(
            replies.matches("\x1b]11;rgb:fafa/fbfb/fcfc\x1b\\").count(),
            2
        );
    }

    #[test]
    fn unset_colors_do_not_answer_dynamic_color_queries() {
        fixture_unset_colors_do_not_answer_dynamic_color_queries(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_unset_colors_do_not_answer_dynamic_color_queries() {
        fixture_unset_colors_do_not_answer_dynamic_color_queries(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_unset_colors_do_not_answer_dynamic_color_queries(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let replies = Arc::new(parking_lot_free_buffer::Buffer::default());
        let responder: TerminalPtyResponder = {
            let replies = replies.clone();
            Arc::new(move |bytes: &[u8]| replies.push(bytes))
        };
        let mut screen = make(20, 4, 100, Some(responder));

        screen.process(b"\x1b]10;?\x07\x1b]11;?\x07");
        let _ = screen.snapshot();

        assert!(replies.take().is_empty());
    }

    #[test]
    fn replayed_color_queries_do_not_write_to_the_pty() {
        fixture_replayed_color_queries_do_not_write_to_the_pty(HeadlessTerminalScreen::new_with_responder);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_responder_replayed_color_queries_do_not_write_to_the_pty() {
        fixture_replayed_color_queries_do_not_write_to_the_pty(
            super::ghostty_responder_tests::ghostty,
        );
    }

    fn fixture_replayed_color_queries_do_not_write_to_the_pty(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
    ) {
        let replies = Arc::new(parking_lot_free_buffer::Buffer::default());
        let responder: TerminalPtyResponder = {
            let replies = replies.clone();
            Arc::new(move |bytes: &[u8]| replies.push(bytes))
        };
        let mut screen = make(20, 4, 100, Some(responder));
        screen.set_query_colors(Some(TerminalQueryColors {
            foreground: (0xee, 0xee, 0xee),
            background: (0x1e, 0x22, 0x2b),
        }));

        screen.process_replay(b"\x1b]10;?\x07\x1b]11;?\x07");
        let _ = screen.snapshot();

        assert!(replies.take().is_empty());
    }

    #[test]
    fn live_input_mode_reflects_engine_state_immediately() {
        fixture_live_input_mode_reflects_engine_state_immediately(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_live_input_mode_reflects_engine_state_immediately() {
        fixture_live_input_mode_reflects_engine_state_immediately(super::ghostty_core_tests::ghostty);
    }

    fn fixture_live_input_mode_reflects_engine_state_immediately(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        assert!(!screen.input_mode().bracketed_paste);
        screen.process(b"\x1b[?2004h");
        assert!(screen.input_mode().bracketed_paste);
    }

    mod parking_lot_free_buffer {
        use std::sync::Mutex;

        #[derive(Default)]
        pub struct Buffer {
            bytes: Mutex<Vec<u8>>,
        }

        impl Buffer {
            pub fn push(&self, bytes: &[u8]) {
                self.bytes.lock().unwrap().extend_from_slice(bytes);
            }

            pub fn take(&self) -> Vec<u8> {
                std::mem::take(&mut self.bytes.lock().unwrap())
            }
        }
    }

    #[test]
    fn snapshot_request_preserves_command_order_without_blocking_caller() {
        fixture_snapshot_request_preserves_command_order_without_blocking_caller(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_snapshot_request_preserves_command_order_without_blocking_caller() {
        fixture_snapshot_request_preserves_command_order_without_blocking_caller(super::ghostty_core_tests::ghostty);
    }

    fn fixture_snapshot_request_preserves_command_order_without_blocking_caller(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"before");
        screen.process(b"\r\x1b[2Kafter");

        let request = screen.snapshot_request(true);
        screen.process(b"\r\x1b[2Klater");

        let requested = request.snapshot();
        let current = screen.snapshot();

        assert!(requested.data.contains("after"));
        assert!(!requested.data.contains("later"));
        assert!(current.data.contains("later"));
    }

    #[test]
    fn keyframe_replaces_previous_screen_and_scrollback() {
        fixture_keyframe_replaces_previous_screen_and_scrollback(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_keyframe_replaces_previous_screen_and_scrollback() {
        fixture_keyframe_replaces_previous_screen_and_scrollback(super::ghostty_core_tests::ghostty);
    }

    fn fixture_keyframe_replaces_previous_screen_and_scrollback(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"old one\r\nold two\r\nold three\r\nold four\r\nold five");

        screen.replace_with_keyframe(b"\x1b[2J\x1b[Hnew one\r\n\x1b[3;1Hnew input");

        let current = screen.snapshot();
        assert!(current.data.contains("new one"));
        assert!(current.data.contains("new input"));
        assert!(!current.data.contains("old one"));
        assert_eq!(current.display_offset, 0);

        screen.scroll_lines(8);
        let scrolled = screen.snapshot();
        assert_eq!(scrolled.display_offset, 0);
        assert!(!scrolled.data.contains("old one"));
    }

    #[test]
    fn visible_keyframe_does_not_add_rows_to_scrollback() {
        fixture_visible_keyframe_does_not_add_rows_to_scrollback(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_visible_keyframe_does_not_add_rows_to_scrollback() {
        fixture_visible_keyframe_does_not_add_rows_to_scrollback(super::ghostty_core_tests::ghostty);
    }

    fn fixture_visible_keyframe_does_not_add_rows_to_scrollback(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix");
        let before = screen.snapshot().total_lines;

        screen.replace_visible_with_keyframe(b"\x1b[?1049l\x1b[H\x1b[2Jcurrent");
        let after = screen.snapshot();

        assert_eq!(after.total_lines, before);
        assert!(after.data.contains("current"));
    }

    #[test]
    fn visible_keyframe_switches_between_primary_and_alternate_buffers() {
        fixture_visible_keyframe_switches_between_primary_and_alternate_buffers(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_visible_keyframe_switches_between_primary_and_alternate_buffers() {
        fixture_visible_keyframe_switches_between_primary_and_alternate_buffers(super::ghostty_core_tests::ghostty);
    }

    fn fixture_visible_keyframe_switches_between_primary_and_alternate_buffers(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"primary");

        screen.replace_visible_with_keyframe(b"\x1b[?1049h\x1b[H\x1b[2Jalternate");
        let alternate = screen.snapshot();
        assert!(alternate.input_mode.alternate_screen);
        assert!(alternate.data.contains("alternate"));

        screen.replace_visible_with_keyframe(b"\x1b[?1049l\x1b[H\x1b[2Jprimary fresh");
        let primary = screen.snapshot();
        assert!(!primary.input_mode.alternate_screen);
        assert!(primary.data.contains("primary fresh"));
        assert!(!primary.data.contains("alternate"));
    }

    #[test]
    fn hides_cursor_when_current_input_row_is_outside_viewport() {
        fixture_hides_cursor_when_current_input_row_is_outside_viewport(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_hides_cursor_when_current_input_row_is_outside_viewport() {
        fixture_hides_cursor_when_current_input_row_is_outside_viewport(super::ghostty_core_tests::ghostty);
    }

    fn fixture_hides_cursor_when_current_input_row_is_outside_viewport(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven");
        let bottom = screen.snapshot();
        assert!(bottom.cursor.visible);

        screen.scroll_lines(2);
        let scrolled = screen.snapshot();

        assert_eq!(scrolled.display_offset, 2);
        assert!(!scrolled.cursor.visible);
    }

    #[test]
    fn pixel_scroll_keeps_fractional_offset_without_synthetic_rows() {
        fixture_pixel_scroll_keeps_fractional_offset_without_synthetic_rows(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_pixel_scroll_keeps_fractional_offset_without_synthetic_rows() {
        fixture_pixel_scroll_keeps_fractional_offset_without_synthetic_rows(super::ghostty_core_tests::ghostty);
    }

    fn fixture_pixel_scroll_keeps_fractional_offset_without_synthetic_rows(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix");

        screen.scroll_pixels(7.0, 10.0);
        let partial = screen.snapshot();
        assert_eq!(partial.display_offset, 0);
        assert_eq!(partial.scroll_pixel_offset, 7.0);

        screen.scroll_pixels(6.0, 10.0);
        let scrolled = screen.snapshot();
        assert!(scrolled.display_offset > 0);
        assert_eq!(scrolled.scroll_pixel_offset, 3.0);
        assert!(
            scrolled
                .cells
                .iter()
                .all(|cell| cell.row >= 0 && (cell.row as usize) < scrolled.rows)
        );

        screen.settle_pixel_scroll();
        assert_eq!(screen.snapshot().scroll_pixel_offset, 3.0);
    }

    #[test]
    fn remote_viewport_snapshot_is_read_only_and_line_limited() {
        fixture_remote_viewport_snapshot_is_read_only_and_line_limited(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_remote_viewport_snapshot_is_read_only_and_line_limited() {
        fixture_remote_viewport_snapshot_is_read_only_and_line_limited(super::ghostty_core_tests::ghostty);
    }

    fn fixture_remote_viewport_snapshot_is_read_only_and_line_limited(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight");
        screen.scroll_lines(2);
        let before = screen.snapshot().display_offset;
        assert!(before > 0);

        let snapshot = screen.remote_viewport_snapshot_request(0, 2, 6).snapshot();

        assert_eq!(screen.snapshot().display_offset, before);
        assert_eq!(snapshot.total_lines, 6);
        assert_eq!(snapshot.display_offset, 0);
        assert!(snapshot.rows >= 4);
        assert!(snapshot.margin_rows > 0);
    }

    #[test]
    fn remote_viewport_snapshot_preserves_wrapped_rows_across_overscan() {
        fixture_remote_viewport_snapshot_preserves_wrapped_rows_across_overscan(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_remote_viewport_snapshot_preserves_wrapped_rows_across_overscan() {
        fixture_remote_viewport_snapshot_preserves_wrapped_rows_across_overscan(super::ghostty_core_tests::ghostty);
    }

    fn fixture_remote_viewport_snapshot_preserves_wrapped_rows_across_overscan(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(5, 3, 100);
        screen.process(b"abcdef\r\none\r\ntwo\r\nthree\r\nfour");

        let snapshot = screen.remote_viewport_snapshot_request(0, 2, 0).snapshot();

        assert_eq!(snapshot.wrapped_rows.len(), snapshot.rows);
        assert!(snapshot.wrapped_rows.iter().any(|wrapped| *wrapped));
    }

    #[test]
    fn set_scrollback_shrinks_history() {
        fixture_set_scrollback_shrinks_history(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_set_scrollback_shrinks_history() {
        fixture_set_scrollback_shrinks_history(super::ghostty_core_tests::ghostty);
    }

    fn fixture_set_scrollback_shrinks_history(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        for index in 0..20 {
            screen.process(format!("line-{index}\r\n").as_bytes());
        }
        assert!(
            screen
                .remote_viewport_snapshot_request(0, 0, 0)
                .snapshot()
                .total_lines
                > 8
        );

        screen.set_scrollback(2);

        let snapshot = screen.remote_viewport_snapshot_request(0, 0, 0).snapshot();
        assert_eq!(snapshot.total_lines, 6);
    }

    #[test]
    fn parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase() {
        fixture_parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_cross_engine_roundtrip() {
        let stable = HeadlessTerminalScreen::new;
        let ghostty = super::ghostty_core_tests::ghostty;
        for (source, target) in [
            (stable as fn(usize, usize, usize) -> HeadlessTerminalScreen, ghostty as fn(usize, usize, usize) -> HeadlessTerminalScreen),
            (ghostty, stable),
        ] {
            for bytes in [
                "\x1b[?1h\x1b[?2004h\x1b[?1004h\x1b[=3;1u\x1b[31;1mstyled\x1b[0m\r\n\x1b]8;;https://example.com\x1b\\\x1b[4:3;58;5;2m中文e\u{301}\x1b[0m\x1b]8;;\x1b\\\x1b[3;4H\x1b[?25l".as_bytes(),
                b"\x1b[?1049h\x1b[?1006h\x1b[?1002hALT UI\r\ninput",
            ] {
                let mut src = source(20, 4, 100);
                src.process_replay(bytes);
                let expected = src.snapshot();
                let mut dst = target(20, 4, 100);
                dst.replace_with_keyframe(expected.data.as_bytes());
                assert_eq!(dst.snapshot(), expected);
            }
            let mut src = source(8, 4, 100);
            src.process_replay("styled\r\nabcdefghijklmnopQRST\r\n中文e\u{301}\r\nlast".as_bytes());
            let baseline = src.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
            let mut dst = target(8, 4, 100);
            dst.rebuild_from_baseline(baseline.history.unwrap().data.as_bytes(), baseline.snapshot.data.as_bytes(), &baseline.snapshot.wrapped_rows);
            for offset in 0..=src.snapshot().total_lines - 4 {
                src.scroll_to_offset(offset);
                dst.scroll_to_offset(offset);
                assert_eq!(dst.snapshot(), src.snapshot(), "offset {offset}");
            }
        }
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_history_preserves_styled_blank_cells() {
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        let mut native = super::ghostty_core_tests::ghostty(20, 4, 100);
        for screen in [&mut stable, &mut native] {
            screen.process_replay(b"\x1b]8;;https://example.com\x1b\\ \x1b]8;;\x1b\\\x1b[58;5;2m \x1b[0m\r\n2\r\n3\r\n4\r\n5");
        }
        assert_eq!(native.primary_history(), stable.primary_history());
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_visible_repaint_keeps_history_and_wraps() {
        let mut src = HeadlessTerminalScreen::new(8, 4, 100);
        let mut dst = super::ghostty_core_tests::ghostty(8, 4, 100);
        for screen in [&mut src, &mut dst] {
            screen.process_replay(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix");
        }
        let before = dst.primary_history().unwrap();
        assert_eq!(src.primary_history().unwrap(), before);
        src.replace_visible_with_keyframe(b"\x1b[?1049l\x1b[0m\x1b[H\x1b[2J");
        src.process_replay("1234567中Z\r\n\x1b[4:3;58;5;2mabcdefghij\x1b[0m".as_bytes());
        let key = src.snapshot();
        dst.replace_visible_with_keyframe(key.data.as_bytes());
        dst.restore_visible_wrapped_rows(&key.wrapped_rows);
        assert_eq!(dst.snapshot(), key);
        assert_eq!(dst.primary_history().unwrap(), before);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_visible_repaint_preserves_current_style_without_sgr_reset() {
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        let mut native = super::ghostty_core_tests::ghostty(20, 4, 100);
        for screen in [&mut stable, &mut native] {
            screen.process_replay(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\x1b[48;5;17m");
            screen.replace_visible_with_keyframe(b"\x1b[?1049l\x1b[H\x1b[2Jcurrent");
        }
        assert_eq!(native.snapshot(), stable.snapshot());
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_origin_and_truncation() {
        let mut src = super::ghostty_core_tests::ghostty(20, 4, 100);
        src.process_replay(b"one\r\ntwo\r\nthree\r\nfour\r\nfive");
        let baseline = src.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
        assert!(!baseline.primary_origin_complete);
        let history = baseline.history.unwrap();
        assert!(history.data.contains("one"));
        assert!(!history.line_limit_truncated);
        assert!(!history.char_limit_truncated);
        let baseline = src.baseline_snapshot_request(20, 2, None).snapshot_with_integrity();
        let history = baseline.history.unwrap();
        assert!(history.line_limit_truncated);
        assert!(history.char_limit_truncated);
        src.process_replay(b"\x1b[?1049hALT");
        let alt = src.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
        assert!(!alt.primary_origin_complete);
        assert!(alt.history.is_none());
        assert!(src.primary_history().is_none());
        src.process_replay(b"\x1b[?1049l");
        src.resize(20, 5);
        assert!(!src.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity().primary_origin_complete);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase() {
        fixture_parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase(super::ghostty_core_tests::ghostty);
    }

    fn fixture_parsed_baseline_preserves_hidden_cursor_for_subsequent_live_erase(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut host = new_screen(20, 4, 100);
        host.process_replay(b"BASE\r\nGAP\r\n\r\nLIVE\x1b[3;1H\x1b[?25l");
        let (history, key) = host.baseline_snapshot_request(200000, 2000, None).snapshot();
        let mut pane = new_screen(20, 4, 100);
        pane.rebuild_from_baseline(history.unwrap().as_bytes(), key.data.as_bytes(), &key.wrapped_rows);
        assert!(pane.snapshot().data.contains("LIVE"));
        host.process_replay(b"\x1b[2KAFTER");
        pane.process_replay(b"\x1b[2KAFTER");
        let expected = host.snapshot();
        let actual = pane.snapshot();
        assert!(actual.data.contains("LIVE"), "hidden cursor must preserve the LIVE row");
        assert_eq!(actual.cells, expected.cells);
        assert_eq!(actual.cursor, expected.cursor);
        assert_eq!(actual.wrapped_rows, expected.wrapped_rows);
    }

    #[test]
    fn parsed_baseline_preserves_styles_wraps_and_host_viewport() {
        fixture_parsed_baseline_preserves_styles_wraps_and_host_viewport(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_parsed_baseline_preserves_styles_wraps_and_host_viewport() {
        fixture_parsed_baseline_preserves_styles_wraps_and_host_viewport(super::ghostty_core_tests::ghostty);
    }

    fn fixture_parsed_baseline_preserves_styles_wraps_and_host_viewport(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(8, 4, 100);
        screen.process(
            "\x1b[31;1mstyled\x1b[0m\r\nabcdefghijklmnopQRST\r\n中文e\u{301}\r\n1234567中Z\r\n"
                .as_bytes(),
        );
        for index in 0..12 {
            screen.process(format!("line-{index}\r\n").as_bytes());
        }
        screen.scroll_to_offset(14);
        let before = screen.snapshot();
        let (history, current) = screen
            .baseline_snapshot_request(8192, 2000, Some(4))
            .snapshot();
        let after = screen.snapshot();
        assert_eq!(
            before, after,
            "export must not move the host's viewport or cursor"
        );
        let history = history.unwrap();
        assert!(history.contains("styled"));
        let mut replay = new_screen(8, 4, 100);
        replay.process_replay(history.as_bytes());
        replay.replace_visible_with_keyframe(current.data.as_bytes());
        replay.restore_visible_wrapped_rows(&current.wrapped_rows);
        replay.scroll_to_offset(before.display_offset);
        let restored = replay.snapshot();
        assert_eq!(restored.total_lines, before.total_lines);
        assert_eq!(restored.cells, before.cells);
        assert_eq!(restored.wrapped_rows, before.wrapped_rows);
        for offset in 0..before.total_lines.saturating_sub(4) {
            screen.scroll_to_offset(offset);
            replay.scroll_to_offset(offset);
            let original = screen.snapshot();
            let restored = replay.snapshot();
            assert_eq!(restored.cells, original.cells, "cells at offset {offset}");
            assert_eq!(
                restored.wrapped_rows, original.wrapped_rows,
                "wraps at offset {offset}"
            );
        }
    }

    #[test]
    fn parsed_baseline_budgets_keep_whole_ansi_rows_and_tail() {
        fixture_parsed_baseline_budgets_keep_whole_ansi_rows_and_tail(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_parsed_baseline_budgets_keep_whole_ansi_rows_and_tail() {
        fixture_parsed_baseline_budgets_keep_whole_ansi_rows_and_tail(super::ghostty_core_tests::ghostty);
    }

    fn fixture_parsed_baseline_budgets_keep_whole_ansi_rows_and_tail(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        for index in 0..50 {
            screen.process(
                format!(
                    "\x1b]8;;https://example.com\x1b\\\x1b[31m中文-{index}\x1b]8;;\x1b\\\x1b[0m\r\n"
                )
                .as_bytes(),
            );
        }
        for budget in [0, 3, 20, 96, 4096] {
            let (data, _) = screen
                .baseline_snapshot_request(budget, 12, None)
                .snapshot();
            let data = data.unwrap();
            assert!(data.chars().count() <= budget);
            let mut replay = new_screen(20, 4, 100);
            replay.process_replay(data.as_bytes());
            replay.process(b"SAFE_MARKER");
            let snapshot = replay.snapshot();
            assert!(
                snapshot.data.contains("SAFE_MARKER"),
                "export cannot leave a torn control sequence"
            );
            assert!(snapshot.total_lines <= 13);
            if budget == 4096 {
                assert!(data.contains("49"));
                assert!(!data.contains("30"));
            }
        }
    }

    #[test]
    fn parsed_baseline_does_not_swap_or_clear_the_alternate_screen() {
        fixture_parsed_baseline_does_not_swap_or_clear_the_alternate_screen(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_recovery_parsed_baseline_does_not_swap_or_clear_the_alternate_screen() {
        fixture_parsed_baseline_does_not_swap_or_clear_the_alternate_screen(super::ghostty_core_tests::ghostty);
    }

    fn fixture_parsed_baseline_does_not_swap_or_clear_the_alternate_screen(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        screen.process(b"primary\r\n\x1b[?1049h\x1b[HALT_UI");
        let before = screen.snapshot();
        let (data, current) = screen
            .baseline_snapshot_request(2048, 2000, None)
            .snapshot();
        assert!(
            data.is_none(),
            "alternate screens keep their existing raw replay semantics"
        );
        assert!(current.input_mode.alternate_screen);
        assert_eq!(before, screen.snapshot());
        screen.process(b"\x1b[?1049l");
        assert!(screen.snapshot().data.contains("primary"));
    }

    #[test]
    fn regenerated_snapshot_keeps_default_background_after_styled_band() {
        fixture_regenerated_snapshot_keeps_default_background_after_styled_band(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_regenerated_snapshot_keeps_default_background_after_styled_band() {
        fixture_regenerated_snapshot_keeps_default_background_after_styled_band(super::ghostty_core_tests::ghostty);
    }

    fn fixture_regenerated_snapshot_keeps_default_background_after_styled_band(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(20, 4, 100);
        // Row 0: a BCE-erased panel band (background-only cells) with wide
        // CJK text. Row 1: default-style wide text after a 3-column gap.
        screen.process("\x1b[H\x1b[48;5;17m\x1b[2K中文面板\x1b[0m\r\n\x1b[3C下一行".as_bytes());
        let snapshot = screen.snapshot();

        // Replay the snapshot data into a fresh screen, as the mobile remote
        // terminal does, and verify the band background does not leak into
        // gap cells on the following row.
        let mut regenerated = new_screen(20, 4, 100);
        regenerated.process(snapshot.data.as_bytes());
        let regenerated = regenerated.snapshot();

        assert!(
            regenerated
                .cells
                .iter()
                .any(|cell| cell.row == 0 && cell.bg == TerminalScreenColor::Indexed { index: 17 }),
            "band row should keep its background"
        );
        for cell in regenerated.cells.iter().filter(|cell| cell.row == 1) {
            assert_eq!(
                cell.bg,
                TerminalScreenColor::Default,
                "row 1 col {} unexpectedly inherited the band background",
                cell.col
            );
        }
    }

    #[test]
    fn keeps_requested_small_viewport_size() {
        fixture_keeps_requested_small_viewport_size(HeadlessTerminalScreen::new);
    }

    #[cfg(feature = "ghostty-vt")]
    #[test]
    fn ghostty_core_keeps_requested_small_viewport_size() {
        fixture_keeps_requested_small_viewport_size(super::ghostty_core_tests::ghostty);
    }

    fn fixture_keeps_requested_small_viewport_size(new_screen: impl Fn(usize, usize, usize) -> HeadlessTerminalScreen) {
        let mut screen = new_screen(5, 3, 100);
        screen.process(b"small");

        let snapshot = screen.snapshot();

        assert_eq!(snapshot.cols, 5);
        assert_eq!(snapshot.rows, 3);
    }
}

#[cfg(test)]
#[test]
fn hidden_primary_observation_is_read_only() {
    let replies = Arc::new(std::sync::Mutex::new(Vec::new()));
    let reply_sink = replies.clone();
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let event_sink = events.clone();
    let mut screen = HeadlessTerminalScreen::new_with_responder(12, 3, 100,
        Some(Arc::new(move |bytes| reply_sink.lock().unwrap().extend_from_slice(bytes))));
    screen.set_event_sink(Arc::new(move |event| event_sink.lock().unwrap().push(event)));
    screen.process_replay("repeat界\r\nrepeat界\r\nabcdefghijklmnop\r\nline4\r\nline5\r\n".as_bytes());
    screen.scroll_to_offset(2);
    let primary = screen.primary_history().unwrap();
    screen.process_replay(b"\x1b[?104");
    screen.process_replay(b"9hALT\x1b[6n\x1b]52;c;aWdub3Jl\x07\x07");
    let alt = screen.snapshot();
    assert!(alt.input_mode.alternate_screen);
    assert_eq!(screen.primary_history().unwrap(), primary);
    assert_eq!(screen.snapshot(), alt);
    assert!(replies.lock().unwrap().is_empty());
    assert!(events.lock().unwrap().is_empty());
    screen.process_replay(b"\x1b[?1049l");
    assert_eq!(screen.primary_history().unwrap(), primary);

    // A synchronized parser batch can contain both the history append and
    // the transition. Capture at dispatch, and mirror inactive-grid reflow.
    screen.process_replay(b"\x1b[?2026hmore\r\n\x1b[?1049hALT\x1b[?2026l");
    assert!(screen.snapshot().input_mode.alternate_screen);
    screen.resize(16, 4);
    screen.set_scrollback(2);
    let resized_hidden = screen.primary_history().unwrap();
    screen.process_replay(b"\x1b[?1049l");
    assert_eq!(screen.primary_history().unwrap(), resized_hidden);
    assert!(replies.lock().unwrap().is_empty());
    assert!(events.lock().unwrap().is_empty());
}

#[cfg(all(test, feature = "ghostty-vt"))]
#[path = "headless_screen/corpus_tests.rs"]
mod corpus_tests;

#[cfg(all(test, feature = "ghostty-vt"))]
mod ghostty_core_tests {
    use super::*;

    pub(super) fn ghostty(cols: usize, rows: usize, scrollback: usize) -> HeadlessTerminalScreen {
        let mut screen = HeadlessTerminalScreen::new_with_backend_at(
            cols, rows, scrollback,
            std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from),
        );
        assert_eq!(screen.backend_kind(), VtBackendKind::Ghostty);
        assert_eq!(screen.backend_fallback_reason(), None);
        screen.scroll_to_bottom();
        screen
    }

    #[test]
    fn ghostty_interception_prompt_cap_and_native_semantics() {
        use crate::ghostty_ffi::CoreTerminal;
        let mut ghost = ghostty(20, 6, 1000);
        let mut stable = HeadlessTerminalScreen::new(20, 6, 1000);
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let mut raw = CoreTerminal::new(20, 6, 1000, path.as_deref()).unwrap();
        // Use complete shell lifecycle markers, alternating BEL and split ST.
        for line in 0..505 {
            let chunks: &[&[u8]] = if line % 2 == 0 {
                &[b"\x1b]13", b"3;A\x07$ ", b"\x1b]133;B\x07cmd\x1b]133;C\x07", b"\x1b]133;D;0\x07\r\n"]
            } else {
                &[b"\x1b]133;A\x1b", b"\\$ ", b"\x1b]133;B\x07cmd\x1b]133;C\x07", b"\x1b]133;D;0\x07\r\n"]
            };
            for chunk in chunks {
                ghost.process_replay(chunk);
                stable.process_replay(chunk);
                raw.write(chunk).unwrap();
            }
        }
        let stable_snapshot = stable.snapshot();
        let ghost_snapshot = ghost.snapshot();
        let expected: Vec<_> = (5..505).collect();
        assert_eq!(stable_snapshot.prompt_marks, expected);
        let native_rows = raw.semantic_prompt_rows().unwrap();
        println!("U7: native primary prompt rows count={}, first={:?}, last={:?}; shared count={}, first={:?}, last={:?}",
            native_rows.len(), native_rows.first(), native_rows.last(),
            expected.len(), expected.first(), expected.last());
        assert_eq!(native_rows, (0..505).collect::<Vec<_>>());
        assert_ne!(native_rows, expected, "native row metadata has no Codux cap");
        assert_eq!(ghost_snapshot.total_lines, stable_snapshot.total_lines);
        assert_eq!(ghost_snapshot.prompt_marks, expected);
        for screen in [&mut ghost, &mut stable] {
            screen.scroll_to_offset(100);
            assert_eq!(screen.snapshot().prompt_marks, expected);
            screen.clear();
            assert!(screen.snapshot().prompt_marks.is_empty());
        }
    }

    #[test]
    fn ghostty_interception_images_scrolled_anchor_and_count_budget() {
        const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
        let mut ghost = ghostty(20, 6, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 6, 100);
        for screen in [&mut ghost, &mut stable] {
            screen.process(b"line\r\n".repeat(9).as_slice());
            screen.process(b"abc");
            let seq = format!("\x1b]1337;File=inline=1;width=2;height=2:{PNG}\x1b\\");
            for byte in seq.as_bytes() {
                screen.process(std::slice::from_ref(byte));
            }
            let snap = screen.snapshot();
            assert_eq!(snap.images.len(), 1);
            let image = &snap.images[0];
            assert_eq!((image.row, image.col, image.cols, image.rows), (3, 3, 2, 2));
            assert_eq!(image.data.as_slice(), general_purpose::STANDARD.decode(PNG).unwrap());
            // Reject non-inline downloads; do not allocate an id or reserve rows.
            let ignored = format!("\x1b]1337;File=inline=0:{PNG}\x07");
            screen.process(ignored.as_bytes());
            assert_eq!(screen.snapshot(), snap);
            let seq = format!("\x1b]1337;File=inline=1:{PNG}\x07");
            for _ in 0..32 {
                screen.process(seq.as_bytes());
            }
            let bottom = screen.snapshot();
            let mut retained = std::collections::BTreeSet::new();
            for offset in 0..=bottom.total_lines - bottom.rows {
                screen.scroll_to_offset(offset);
                retained.extend(screen.snapshot().images.iter().map(|image| image.id));
            }
            assert_eq!(retained, (1..=32).collect(), "only the oldest image is evicted");
            screen.scroll_to_bottom();
        }
        assert_eq!(ghost.snapshot(), stable.snapshot());
    }

    #[test]
    fn ghostty_interception_image_byte_budget() {
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let mut worker = TerminalScreenWorker::new(Box::new(
            ghostty_engine::GhosttyEngine::new(20, 6, 100, None, path.as_deref()).unwrap()
        ));
        // Storage accounting counts decoded bytes, not the base64 representation.
        // Use shared backing data to test exact budget boundaries without large decoding work.
        let payload = Arc::new(vec![0; 16 * 1024 * 1024]);
        for id in 0..5 {
            worker.images.push(StoredInlineImage {
                id, line: 0, col: 0, rows: 1, cols: 1, alt_screen: false,
                pixel_width: 1, pixel_height: 1, data: payload.clone(),
            });
            worker.enforce_image_budget();
            assert_eq!(worker.images.len(), (id as usize + 1).min(4));
        }
        assert_eq!(worker.images.iter().map(|image| image.id).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    }

    #[test]
    fn ghostty_interception_native_image_media_disabled() {
        use crate::ghostty_ffi::CoreTerminal;
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let raw = CoreTerminal::new(20, 6, 100, path.as_deref()).unwrap();
        assert_eq!(raw.external_image_media().unwrap(), (false, false, false));
    }

    #[test]
    fn ghostty_interception_marks_ignore_viewport_offset_and_alt_history() {
        let mut ghost = ghostty(20, 6, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 6, 100);
        for screen in [&mut ghost, &mut stable] {
            screen.process(b"line\r\n".repeat(10).as_slice());
            screen.scroll_to_offset(4);
            screen.process(b"\x1b]133;A\x07$ ");
            assert_eq!(screen.snapshot().prompt_marks, vec![10]);
            screen.scroll_to_bottom();
            screen.process(b"\x1b[?1049h\x1b[3;1H\x1b]133;A\x07alt");
            assert_eq!(screen.snapshot().prompt_marks, vec![2]);
        }
    }

    #[test]
    fn ghostty_core_snapshot_fields() {
        let mut native = ghostty(20, 4, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        for text in [
            "\x1b]2;demo\x07\x1b[1;2;3;4:3;58;2;255;0;10;31;48;5;4mcurly\x1b[0m",
            "\x1b[4:2mD\x1b[4:4mO\x1b[4:5;58;5;9mA\x1b[0m",
            "\x1b]8;;https://example.com/a&b\x1b\\第e\u{301}\x1b]8;;\x1b\\",
            "\r\n012345678901234567890123\x1b[?1;2004;1004;1002;1006h\x1b[>15u\x1b[6 q",
            "\x1b[?25l",
        ] {
            for screen in [&mut native, &mut stable] { screen.process(text.as_bytes()); }
            assert_eq!(native.snapshot(), stable.snapshot(), "after {text:?}");
        }
    }

    #[test]
    fn ghostty_core_clear_resets_partial_parser() {
        let mut native = ghostty(20, 4, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        for screen in [&mut native, &mut stable] {
            screen.process(b"old\x1b]2;unfinished");
            screen.clear();
            screen.process(b"ready");
        }
        assert_eq!(native.snapshot(), stable.snapshot());
    }

    #[test]
    fn ghostty_core_capped_history_and_zero_limit() {
        let mut native = ghostty(80, 4, 500);
        let mut stable = HeadlessTerminalScreen::new(80, 4, 500);
        for screen in [&mut native, &mut stable] {
            for row in 0..600 {
                screen.process(format!("line-{row:04}\r\n").as_bytes());
            }
            screen.scroll_to_offset(500);
        }
        let retained = native.snapshot();
        assert_eq!(retained.display_offset, 24, "fixed 1.0.2 sub-page eviction fixture");
        assert_eq!(retained.total_lines, 4 + retained.display_offset);
        assert_eq!(stable.snapshot().total_lines, 504);
        assert_eq!(stable.snapshot().display_offset, 500);
        // Native retention is page-granular, not an exact ring of 500 rows.
        // Compare the same retained tail, then independently check the cap.
        stable.scroll_to_offset(retained.display_offset);
        let expected = stable.snapshot();
        assert_eq!(retained.cells, expected.cells);
        assert_eq!(retained.data, expected.data);
        assert_eq!(retained.wrapped_rows, expected.wrapped_rows);
        assert_eq!(retained.cursor, expected.cursor);
        for screen in [&mut native, &mut stable] {
            screen.set_scrollback(0);
            screen.scroll_to_offset(500);
        }
        assert_eq!(native.snapshot(), stable.snapshot());
        for screen in [&mut native, &mut stable] {
            screen.set_scrollback(500);
            screen.process(b"new\r\n");
            screen.scroll_to_offset(500);
        }
        assert_eq!(native.snapshot(), stable.snapshot());
    }

    #[test]
    fn ghostty_core_cursor_and_mode_transitions() {
        let mut native = ghostty(20, 4, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        for text in [
            "\x1b[1;7;8;9mX\x1b[0m\x1b[48;2;1;2;3m\x1b[2K\x1b[0m",
            "第\x1b[1;3H\x1b[2 q",
            "\x1b[4 q",
            "\x1b[6 q",
            "\x1b[?1000;1005h",
            "\x1b[?1000;1005l\x1b[?1003;1006h",
            "\x1b[?1003;1006;1007l\x1b[>31u",
            "\x1b[<u\x1b[?25l",
            "\x1b[?25h\x1b[?1007h",
        ] {
            for screen in [&mut native, &mut stable] { screen.process(text.as_bytes()); }
            assert_eq!(native.snapshot_request(false).snapshot(), stable.snapshot_request(false).snapshot(), "after {text:?}");
        }
    }

    #[test]
    fn ghostty_core_feed_resize_and_scroll() {
        let mut native = ghostty(20, 4, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        let mut bytes = vec![b'x'; PROCESS_CHUNK_BYTES - 1];
        bytes.extend_from_slice("第\x1b[2J\x1b[Hready".as_bytes());
        for screen in [&mut native, &mut stable] {
            screen.process(&bytes);
            screen.resize(25, 5);
            screen.process(b"\x1b[?1049h\x1b[Halternate");
            screen.resize(30, 6);
            screen.resize(25, 5);
        }
        let a = native.snapshot();
        let b = stable.snapshot();
        assert_eq!(a, b);
        let mut native = ghostty(20, 4, 100);
        let mut stable = HeadlessTerminalScreen::new(20, 4, 100);
        for screen in [&mut native, &mut stable] {
            screen.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix");
            screen.scroll_to_offset(2);
        }
        assert_eq!(native.snapshot(), stable.snapshot());
    }
}

#[cfg(all(test, feature = "ghostty-vt"))]
mod ghostty_responder_tests {
    use super::*;

    pub(super) fn ghostty(
        cols: usize,
        rows: usize,
        scrollback: usize,
        responder: Option<TerminalPtyResponder>,
    ) -> HeadlessTerminalScreen {
        let screen = HeadlessTerminalScreen::new_with_backend_path(
            VtBackendKind::Ghostty,
            cols,
            rows,
            scrollback,
            responder,
            std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from),
        );
        assert_eq!(screen.backend_kind(), VtBackendKind::Ghostty);
        assert_eq!(screen.backend_fallback_reason(), None);
        screen
    }

    fn response(
        make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
        chunks: &[&[u8]],
    ) -> Vec<u8> {
        let replies = Arc::new(std::sync::Mutex::new(Vec::new()));
        let captured = replies.clone();
        let mut screen = make(
            20,
            4,
            100,
            Some(Arc::new(move |bytes| {
                captured.lock().unwrap().extend_from_slice(bytes)
            })),
        );
        for chunk in chunks {
            screen.process(chunk);
        }
        let _ = screen.snapshot();
        let result = replies.lock().unwrap().clone();
        result
    }

    #[test]
    fn ghostty_responder_exact_query_matrix() {
        let cases: &[(&str, &[&[u8]])] = &[
            ("DSR", &[b"\x1b[5n"]),
            ("CPR", &[b"hi\x1b[", b"6n"]),
            ("DECRQM", &[b"\x1b[?2004$p\x1b[?2004h\x1b[?2004$p\x1b[?9999$p\x1b[?2026$p\x1b[4$p"]),
            ("CPR origin", &[b"\x1b[2;4r\x1b[?6h\x1b[2;4H\x1b[6n"]),
            ("DECRQM supported/default", &[b"\x1b[?1$p\x1b[?3$p\x1b[?6$p\x1b[?7$p\x1b[?12$p\x1b[?25$p\x1b[?1000$p\x1b[?1002$p\x1b[?1003$p\x1b[?1004$p\x1b[?1005$p\x1b[?1006$p\x1b[?1007$p\x1b[?1042$p\x1b[?1049$p\x1b[?2004$p\x1b[?2026$p\x1b[20$p\x1b[?47$p\x1b[?69$p\x1b[2$p"]),
            ("DECRQM urgency toggles", &[b"\x1b[?1042$p\x1b[?1042l\x1b[?1042$p\x1b[?1042h\x1b[?1042$p"]),
            ("CPR multiple / private", &[b"\x1b[6nhello\x1b[6n\x1b[?6n\r\n\x1b[6n"]),
            ("XTWINOPS geometry", &[b"\x1b[14t\x1b[18t\x1b[16t\x1b[19t"]),
            ("DA", &[b"\x1b[c\x1b[>c\x1b[=c"]),
            ("kitty", &[b"\x1b[?u\x1b[>3u\x1b[?u\x1b[<u\x1b[?u"]),
            ("XTVERSION", &[b"\x1b[>q"]),
            ("OSC10/11", &[b"\x1b]10;?\x07\x1b]11;?\x1b\\", b"\x1b]10;rgb:12/34/56\x07\x1b]11;rgb:ab/cd/ef\x07\x1b]10;?\x07\x1b]11;?\x1b\\"]),
            ("OSC4", &[b"\x1b]4;2;?\x07", b"\x1b]4;2;rgb:12/34/56\x07\x1b]4;2;?\x07", b"\x1b]104;2\x07\x1b]4;2;?\x1b\\"]),
            ("OSC deferred colors", &[b"\x1b]4;2;?\x07\x1b[5n\x1b]4;2;rgb:12/34/56\x07\x1b]10;?\x1b\\\x1b]10;rgb:ab/cd/ef\x07\x1b[6n", b"\x1b]4;2;?\x07\x1b]104;2\x07"]),
            ("OSC multi colors", &[b"\x1b]4;1;rgb:11/22/33;2;rgb:44/55/66\x07", b"\x1b]4;1;?;2;?\x1b\\"]),
            ("clipboard read / title report", &[b"\x1b]2;demo\x07\x1b]52;c;?\x07\x1b[21t"]),
        ];
        let mut failures = Vec::new();
        for (name, chunks) in cases {
            let expected = response(HeadlessTerminalScreen::new_with_responder, chunks);
            let actual = response(ghostty, chunks);
            eprintln!(
                "{name}: stable={:?}, ghostty={:?}",
                String::from_utf8_lossy(&expected),
                String::from_utf8_lossy(&actual)
            );
            if actual != expected {
                failures.push(name);
            }
        }
        assert!(failures.is_empty(), "query mismatches: {failures:?}");
    }

    #[test]
    fn ghostty_responder_replay_sync_does_not_escape_on_live_end() {
        let replies = Arc::new(std::sync::Mutex::new(Vec::new()));
        let out = replies.clone();
        let mut screen = ghostty(
            20,
            4,
            100,
            Some(Arc::new(move |bytes| {
                out.lock().unwrap().extend_from_slice(bytes)
            })),
        );
        screen.set_query_colors(Some(TerminalQueryColors {
            foreground: (1, 2, 3),
            background: (4, 5, 6),
        }));
        screen.process_replay(b"\x1b[?2026h\x1b]10;?\x07");
        let _ = screen.snapshot();
        assert!(replies.lock().unwrap().is_empty());
        screen.process(b"\x1b[?2026l\x1b[5n");
        let _ = screen.snapshot();
        assert_eq!(*replies.lock().unwrap(), b"\x1b[0n");
    }

    #[test]
    fn ghostty_responder_many_queries_complete_worker_barrier() {
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let out = count.clone();
            let mut screen = ghostty(
                20,
                4,
                100,
                Some(Arc::new(move |bytes| {
                    assert_eq!(bytes, b"\x1b[0n");
                    out.fetch_add(1, Ordering::Relaxed);
                })),
            );
            let stream = b"\x1b[5n".repeat(20_000);
            screen.process_replay(&stream);
            screen.process(&stream);
            let _ = screen.snapshot();
            done_tx.send(count.load(Ordering::Relaxed)).unwrap();
        });
        assert_eq!(
            done_rx
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap(),
            20_000
        );
    }
    #[test]
    fn ghostty_responder_clipboard_policy_preserves_text_events() {
        fn collect(
            make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
        ) -> Vec<TerminalScreenEvent> {
            let events = Arc::new(std::sync::Mutex::new(Vec::new()));
            let sink = events.clone();
            let mut screen = make(20, 4, 100, None);
            screen.set_event_sink(Arc::new(move |event| sink.lock().unwrap().push(event)));
            screen.process(b"\x1b]52;c;aGVsbG8=\x07\x1b]52;p;d29ybGQ=\x1b\\\x1b]52;s;dGV4dA==\x07\x1b]52;c;\x07\x1b]52;c;?\x07\x07");
            let _ = screen.snapshot();
            let result = events.lock().unwrap().clone();
            result
        }
        let stable = collect(HeadlessTerminalScreen::new_with_responder);
        let native = collect(ghostty);
        assert_eq!(native, stable);
    }

    #[test]
    fn ghostty_responder_color_configuration_reset_and_clear() {
        fn collect(
            make: impl Fn(usize, usize, usize, Option<TerminalPtyResponder>) -> HeadlessTerminalScreen,
        ) -> Vec<u8> {
            let replies = Arc::new(std::sync::Mutex::new(Vec::new()));
            let out = replies.clone();
            let mut screen = make(
                20,
                4,
                100,
                Some(Arc::new(move |bytes| {
                    out.lock().unwrap().extend_from_slice(bytes)
                })),
            );
            screen.set_query_colors(Some(TerminalQueryColors {
                foreground: (1, 2, 3),
                background: (4, 5, 6),
            }));
            screen.process(b"\x1b]10;rgb:12/34/56\x07\x1b]4;2;rgb:11/22/33\x07");
            screen.clear();
            screen.process(b"\x1b]10;?\x07\x1b]11;?\x07\x1b]4;2;?\x07");
            screen.set_query_colors(None);
            screen.process(b"\x1b]10;?\x07\x1b]11;?\x07");
            let _ = screen.snapshot();
            let result = replies.lock().unwrap().clone();
            result
        }
        assert_eq!(
            collect(ghostty),
            collect(HeadlessTerminalScreen::new_with_responder)
        );
    }
    #[test]
    fn ghostty_responder_internal_clear_does_not_defer_events_to_live() {
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let captured = events.clone();
        let mut screen = ghostty(20, 4, 100, None);
        screen.set_event_sink(Arc::new(move |event| captured.lock().unwrap().push(event)));
        screen.process_replay(b"\x1b]52;c;aGVsbG8=");
        screen.clear_keep_prompt();
        screen.process(b"live");
        let _ = screen.snapshot();
        assert!(events.lock().unwrap().is_empty());
    }
    #[test]
    fn ghostty_responder_replay_and_split_events() {
        let replies = Arc::new(std::sync::Mutex::new(Vec::new()));
        let out = replies.clone();
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = events.clone();
        let mut screen = ghostty(
            20,
            4,
            100,
            Some(Arc::new(move |bytes| {
                out.lock().unwrap().extend_from_slice(bytes)
            })),
        );
        screen.set_event_sink(Arc::new(move |event| sink.lock().unwrap().push(event)));
        screen.process_replay(b"\x1b[5n\x1b[c\x1b[?u\x1b]52;c;aGVsbG8=\x07\x07");
        screen.process(b"\x1b]52;c;aGVs");
        screen.process(b"bG8=\x1b\\\x1b]52;c;?\x07\x07\x1b[5n");
        let _ = screen.snapshot();
        assert_eq!(
            *events.lock().unwrap(),
            vec![
                TerminalScreenEvent::ClipboardStore("hello".into()),
                TerminalScreenEvent::Bell
            ]
        );
        assert_eq!(*replies.lock().unwrap(), b"\x1b[0n");
    }
}
