use super::*;

const POWERSHELL_MARKER: &[u8] = include_bytes!("../../tests/fixtures/t26/powershell-marker.ans");
const POWERSHELL_INDEX: &str = include_str!("../../tests/fixtures/t26/powershell-marker.idx");
const POWERSHELL_RESIZE: &[u8] = include_bytes!("../../tests/fixtures/t26/powershell-resize.ans");

fn pair(cols: usize, rows: usize, cap: usize) -> [HeadlessTerminalScreen; 2] {
    [
        HeadlessTerminalScreen::new(cols, rows, cap),
        super::ghostty_core_tests::ghostty(cols, rows, cap),
    ]
}

fn feed(screens: &mut [HeadlessTerminalScreen; 2], bytes: &[u8]) {
    for screen in screens {
        screen.process(bytes);
    }
}

fn diff(label: &str, a: &TerminalScreenSnapshot, g: &TerminalScreenSnapshot) -> Vec<String> {
    let a_json = serde_json::to_value(a).unwrap();
    let g_json = serde_json::to_value(g).unwrap();
    let mut fields = Vec::new();
    let mut names: Vec<_> = a_json
        .as_object()
        .unwrap()
        .keys()
        .chain(g_json.as_object().unwrap().keys())
        .collect();
    names.sort();
    names.dedup();
    for field in names {
        if a_json.get(field) != g_json.get(field) {
            fields.push(field.clone());
            if field != "cells" {
                println!(
                    "{label} {field}: Alacritty={} Ghostty={}",
                    a_json[field], g_json[field]
                );
            } else {
                let ac = a_json[field].as_array().unwrap();
                let gc = g_json[field].as_array().unwrap();
                println!(
                    "{label} cells: length {} vs {}, first differing cell {:?}",
                    ac.len(),
                    gc.len(),
                    ac.iter().zip(gc).find(|(a, g)| a != g)
                );
            }
        }
    }
    if a.images != g.images {
        fields.push("images".into());
    }
    println!("{label}: differing fields={fields:?}");
    fields
}

fn check(label: &str, screens: &[HeadlessTerminalScreen; 2]) {
    let a = screens[0].snapshot();
    let g = screens[1].snapshot();
    assert!(diff(label, &a, &g).is_empty(), "{label}");
}

#[test]
fn ghostty_corpus_recorded_powershell() {
    let mut screens = pair(107, 32, 500);
    let mut end = 0;
    for (read, line) in POWERSHELL_INDEX.lines().enumerate() {
        let values: Vec<usize> = line
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        assert_eq!(values.len(), 3);
        assert_eq!(values[1], end);
        end += values[2];
        feed(&mut screens, &POWERSHELL_MARKER[values[1]..end]);
        check(&format!("capture read {read}"), &screens);
    }
    assert_eq!(end, POWERSHELL_MARKER.len());
    assert!(
        screens[0]
            .snapshot()
            .data
            .contains("T36-PTY-889c0f6539c14e81")
    );
}

#[test]
fn ghostty_corpus_unicode_styles_and_alt_screen() {
    let mut screens = pair(32, 6, 500);
    for (label, input) in [
        ("CJK and emoji", "中文 日本語 😀 e\u{301}\r\n"),
        (
            "SGR",
            "\x1b[1;3;4:3;58;2;20;40;60;38;5;9;48;2;1;2;3mstyled\x1b[0m\r\n",
        ),
        (
            "OSC8",
            "\x1b]8;;https://example.com/t26\x1b\\link\x1b]8;;\x1b\\\r\n",
        ),
        (
            "OSC133",
            "\x1b]133;A\x07prompt> \x1b]133;B\x07x\x1b]133;C\x07\r\nresult\x1b]133;D;0\x07\r\n",
        ),
        (
            "title and modes",
            "\x1b]2;t26\x07\x1b[?1;2004;1004;1006h\x1b[6 q",
        ),
        ("alt enter", "\x1b[?1049h\x1b[Halt 界\x1b[?25l"),
        ("alt exit", "\x1b[?1049l\x1b[?25h"),
    ] {
        for chunk in input.as_bytes().chunks(3) {
            feed(&mut screens, chunk);
        }
        check(label, &screens);
    }
    for screen in &mut screens {
        screen.scroll_to_offset(1);
    }
    check("scrolled", &screens);
}

#[test]
fn ghostty_corpus_osc52_events() {
    let mut screens = pair(32, 6, 500);
    let mut events = Vec::new();
    for screen in &mut screens {
        let stored = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = stored.clone();
        screen.set_event_sink(Arc::new(move |event| sink.lock().unwrap().push(event)));
        events.push(stored);
    }
    feed(&mut screens, b"\x1b]52;c;aGVs");
    feed(&mut screens, b"bG8=\x1b\\\x1b]52;c;?\x07bell\x07");
    for screen in &mut screens {
        screen.process_replay(b"\x1b]52;c;aWdub3Jl\x07\x07");
    }
    check("OSC52 live/replay", &screens);
    for events in events {
        assert_eq!(
            *events.lock().unwrap(),
            [
                TerminalScreenEvent::ClipboardStore("hello".into()),
                TerminalScreenEvent::Bell,
            ]
        );
    }
}

#[test]
fn ghostty_corpus_page_retention() {
    let mut screens = pair(80, 4, 500);
    for row in 0..600 {
        feed(&mut screens, format!("line-{row:04}\r\n").as_bytes());
    }
    let [a, g] = screens.each_ref().map(|s| s.snapshot());
    let retained = g.total_lines - g.rows;
    println!(
        "600 lines at 80x4, cap 500: Alacritty={} Ghostty={}",
        a.total_lines - a.rows,
        retained
    );
    assert_eq!(a.total_lines - a.rows, 500);
    let expected_difference: &[&str] = if retained == 500 { &[] } else { &["totalLines"] };
    assert_eq!(diff("page cap bottom", &a, &g), expected_difference);
    let ah = screens[0].primary_history().unwrap().1;
    let gh = screens[1].primary_history().unwrap().1;
    assert_eq!(gh.len(), retained);
    assert_eq!(gh, ah[ah.len() - retained..]);
    for offset in 0..=retained {
        let a = screens[0].snapshot_at_offset_request(offset).snapshot();
        let g = screens[1].snapshot_at_offset_request(offset).snapshot();
        assert_eq!(
            diff(&format!("page common offset {offset}"), &a, &g),
            expected_difference
        );
    }
    let before = screens[1].snapshot();
    let a = screens[0]
        .remote_viewport_snapshot_request(3, 2, 12)
        .snapshot();
    let g = screens[1]
        .remote_viewport_snapshot_request(3, 2, 12)
        .snapshot();
    assert!(diff("page overscan common limited window", &a, &g).is_empty());
    assert_eq!(screens[1].snapshot(), before);
    for screen in &mut screens {
        screen.scroll_to_offset(500);
    }
    assert_eq!(screens[1].snapshot().display_offset, retained);
    assert_eq!(screens[0].snapshot().display_offset, 500);
    for screen in &mut screens {
        screen.set_scrollback(0);
        screen.scroll_to_offset(500);
    }
    check("page zero cap", &screens);
    assert_eq!(retained, 24, "fixed 1.0.2 sub-page eviction fixture");
}

#[test]
fn ghostty_corpus_cap_change_does_not_resurrect_discarded_rows() {
    let mut screens = pair(80, 4, 500);
    for row in 0..40 {
        feed(&mut screens, format!("line-{row:04}\r\n").as_bytes());
    }
    for screen in &mut screens {
        screen.set_scrollback(2);
    }
    check("shrink to 2", &screens);
    let retained = screens[1].primary_history().unwrap().1;
    assert_eq!(retained.len(), 2);
    for screen in &mut screens {
        screen.set_scrollback(500);
    }
    let [a, g] = screens.each_ref().map(|s| s.snapshot());
    diff("raise after shrink", &a, &g);
    assert_eq!(screens[1].primary_history().unwrap().1, retained);
    check("raised cap", &screens);
    feed(&mut screens, b"new\r\n");
    check("new line after raise", &screens);
    for screen in &mut screens {
        screen.resize(100, 4);
    }
    check("wider after raise", &screens);
    assert_eq!(screens[0].primary_history(), screens[1].primary_history());
    for screen in &mut screens {
        screen.clear();
    }
    feed(&mut screens, b"fresh\r\n");
    check("clear after raise", &screens);
}

#[test]
fn ghostty_corpus_hidden_primary_cap_change() {
    let mut screens = pair(80, 4, 500);
    for row in 0..40 {
        feed(&mut screens, format!("line-{row:04}\r\n").as_bytes());
    }
    feed(&mut screens, b"\x1b[?1049hALT");
    for screen in &mut screens {
        screen.set_scrollback(2);
        screen.set_scrollback(500);
    }
    feed(&mut screens, b"\x1b[?1049l");
    check("hidden primary after raise", &screens);
    assert_eq!(screens[0].primary_history(), screens[1].primary_history());
}

#[test]
fn ghostty_corpus_cap_during_output_and_alt_switch() {
    let mut screens = pair(80, 4, 2);
    let mut bytes = String::new();
    for row in 0..40 {
        bytes.push_str(&format!("line-{row:04}\r\n"));
    }
    bytes.push_str("\x1b[?1049hALT");
    feed(&mut screens, bytes.as_bytes());
    for screen in &mut screens {
        screen.set_scrollback(500);
    }
    feed(&mut screens, b"\x1b[?1049l");
    check("output and alt in same chunk before raising cap", &screens);
    assert_eq!(screens[0].primary_history(), screens[1].primary_history());
}

#[test]
fn ghostty_corpus_clipped_wrap_reflow() {
    let text = "OLD00000OLD11111OLD22222KEEP3333KEEP4444KEEP5555KEEP6666KEEP7777KEEP8888";
    for cols in [16, 80] {
        let mut screens = pair(8, 4, 500);
        feed(&mut screens, text.as_bytes());
        for screen in &mut screens {
            screen.set_scrollback(2);
            screen.set_scrollback(500);
        }
        check("clipped wrapped line", &screens);
        for screen in &mut screens {
            screen.resize(cols, 4);
        }
        let [a, g] = screens.each_ref().map(|s| s.snapshot());
        diff(&format!("clipped wrapped line widened to {cols}"), &a, &g);
        for (index, screen) in screens.iter().enumerate() {
            let s = screen.snapshot();
            let h = screen.primary_history().unwrap().1;
            let all = h.iter().map(|r| r.0.as_str()).collect::<String>() + &s.data;
            println!(
                "width {cols} engine {index}: history={h:?}, visible={:?}",
                s.data
            );
            for token in ["KEEP3333", "KEEP4444", "KEEP5555", "KEEP6666", "KEEP7777", "KEEP8888"] {
                assert_eq!(all.matches(token).count(), 1);
            }
            for token in ["OLD00000", "OLD11111", "OLD22222"] {
                let expected = usize::from(index == 1 && (cols == 80 || token == "OLD22222"));
                assert_eq!(all.matches(token).count(), expected, "width {cols}, engine {index}, {token}");
            }
            let kept = "KEEP3333KEEP4444KEEP5555KEEP6666KEEP7777KEEP8888";
            let expected_text = match (index, cols) {
                (1, 16) => format!("OLD22222{kept}"),
                (1, 80) => format!("OLD00000OLD11111OLD22222{kept}"),
                _ => kept.to_owned(),
            };
            assert_eq!(all.matches("OLD").count(), expected_text.matches("OLD").count());
            assert_eq!(a3_buffer_text(screen), expected_text);
        }
    }
}

#[test]
fn ghostty_corpus_user_cap_wrap_reflow() {
    let mut screens = pair(8, 4, 500);
    let input = "OLD00000".repeat(51) + &"KEEP0000".repeat(204);
    feed(&mut screens, input.as_bytes());
    for screen in &mut screens {
        screen.set_scrollback(200);
        screen.set_scrollback(500);
    }
    check("user cap shrink and raise", &screens);
    assert_eq!(screens[0].primary_history(), screens[1].primary_history());
    for screen in &mut screens {
        screen.resize(16, 4);
    }
    let mut counts = Vec::new();
    for screen in &screens {
        let s = screen.snapshot();
        let h = screen.primary_history().unwrap().1;
        let all = h.iter().map(|r| r.0.as_str()).collect::<String>() + &s.data;
        counts.push((
            all.matches("OLD00000").count(),
            all.matches("KEEP0000").count(),
        ));
    }
    println!("500 -> 200 -> 500, reflow 8 -> 16: (old, retained)={counts:?}");
    assert_eq!(counts, [(0, 204), (1, 204)]);
}

#[test]
fn ghostty_corpus_complex_emoji() {
    let mut screens = pair(32, 6, 500);
    let input = "A👩\u{200d}💻B 🇨🇳 C ❤️ D 👍🏽 E";
    feed(&mut screens, input.as_bytes());
    let [a, g] = screens.each_ref().map(|s| s.snapshot());
    assert_eq!(diff("complex emoji", &a, &g), ["cells", "cursor", "data"]);
    for s in [&a, &g] {
        assert!(s.data.contains(input));
        for cells in s.cells.windows(2) {
            assert!(cells[0].col + cells[0].width <= cells[1].col);
        }
        let last = s.cells.last().unwrap();
        assert_eq!(last.text, "E");
        assert_eq!(s.cursor.col, last.col + last.width);
    }
    assert_eq!((a.cursor.col, g.cursor.col), (22, 24));
    for (index, original) in [&a, &g].into_iter().enumerate() {
        let mut replay = pair(32, 6, 500);
        for screen in &mut replay {
            screen.replace_with_keyframe(original.data.as_bytes());
        }
        assert_eq!(replay[index].snapshot(), *original);
        let other = replay[1 - index].snapshot();
        assert!(other.data.contains(input));
        println!(
            "complex emoji roundtrip engine {index} -> {} cursor={:?}",
            1 - index,
            other.cursor
        );
    }
}

#[test]
fn ghostty_corpus_recorded_resize() {
    let mut screens = pair(80, 8, 500);
    let mut start = 0;
    for (marker, cols, rows) in [
        ("initial-ready\r\n", 80, 8),
        ("phase-1-80x16\r\n", 80, 16),
        ("phase-2-40x8\r\n", 40, 8),
        ("phase-3-100x20\r\n", 100, 20),
        ("phase-4-80x12\r\n", 80, 12),
        ("phase-5-80x8\r\n", 80, 8),
    ] {
        let end = start
            + POWERSHELL_RESIZE[start..]
                .windows(marker.len())
                .position(|w| w == marker.as_bytes())
                .unwrap()
            + marker.len();
        for screen in &mut screens {
            screen.resize(cols, rows);
        }
        feed(&mut screens, &POWERSHELL_RESIZE[start..end]);
        start = end;
        let [a, g] = screens.each_ref().map(|s| s.snapshot());
        let fields = diff(marker.trim(), &a, &g);
        if matches!(
            marker,
            "phase-1-80x16\r\n" | "phase-3-100x20\r\n" | "phase-4-80x12\r\n"
        ) {
            assert_eq!(fields, ["cells", "cursor", "data", "totalLines"]);
        } else {
            assert!(fields.is_empty());
        }
        for screen in &screens {
            let snapshot = screen.snapshot();
            assert_eq!((snapshot.cols, snapshot.rows), (cols, rows));
            let history = screen.primary_history().unwrap().1;
            let all = history.iter().map(|r| r.0.as_str()).collect::<String>() + &snapshot.data;
            let mut previous = None;
            for row in 0..40 {
                let token = format!("history-{row:02}");
                assert_eq!(all.matches(&token).count(), 1, "{marker}");
                let position = all.find(&token).unwrap();
                assert!(previous.is_none_or(|p| p < position));
                previous = Some(position);
            }
            assert!(snapshot.data.contains(marker.trim()));
        }
    }
    feed(&mut screens, &POWERSHELL_RESIZE[start..]);
    check("resize final", &screens);
}

// A3 evidence uses cell text independently of the ANSI encoder. Geometry is
// recorded even when native grapheme widths differ.
const A3_SEQUENCES: &[(&str, &str)] = &[
    ("family", "👨‍👩‍👧‍👦"),
    ("profession", "👩🏽‍💻"),
    ("flags", "🇨🇳🇺🇸"),
    ("vs16", "❤️"),
    ("skin", "👍🏽"),
    ("keycap", "1️⃣"),
    ("mixed", "中文👩‍💻界🇯🇵"),
];

fn a3_row(s: &TerminalScreenSnapshot, row: i32) -> String {
    let mut cells: Vec<_> = s.cells.iter().filter(|c| c.row == row).collect();
    cells.sort_by_key(|c| c.col);
    // Default-style blank cells are omitted from the DTO; reconstruct gaps
    // without treating wide-cell continuation columns as spaces.
    let mut text = String::new();
    let mut col = 0;
    for cell in cells {
        text.push_str(&" ".repeat(cell.col.saturating_sub(col)));
        text.push_str(&cell.text);
        col = cell.col + cell.width;
    }
    text
}

fn a3_text(s: &TerminalScreenSnapshot) -> String {
    (0..s.rows as i32)
        .map(|row| a3_row(s, row).trim_end().to_owned())
        .collect()
}

fn a3_buffer_text(screen: &HeadlessTerminalScreen) -> String {
    let s = screen.snapshot();
    let mut text = String::new();
    for offset in (1..=s.total_lines - s.rows).rev() {
        let top = screen.snapshot_at_offset_request(offset).snapshot();
        text.push_str(a3_row(&top, 0).trim_end());
    }
    text.push_str(&a3_text(&s));
    text
}

fn a3_observe(label: &str, index: usize, s: &TerminalScreenSnapshot) -> bool {
    let mut cells: Vec<_> = s.cells.iter().collect();
    cells.sort_by_key(|c| (c.row, c.col));
    let spans: Vec<_> = cells
        .iter()
        .map(|c| (c.row, c.col, c.width, &c.text))
        .collect();
    let valid = cells.iter().all(|c| {
        c.row >= 0 && (c.row as usize) < s.rows && c.width > 0 && c.col + c.width <= s.cols
    }) && cells
        .windows(2)
        .all(|w| w[0].row != w[1].row || w[0].col + w[0].width <= w[1].col)
        && s.cursor.row < s.rows
        && s.cursor.col < s.cols;
    println!(
        "A3 {label} engine={index} size={}x{} totalLines={} cursor=({}, {}) wrappedRows={:?} valid={valid} cells={spans:?} data={:?}",
        s.cols, s.rows, s.total_lines, s.cursor.row, s.cursor.col, s.wrapped_rows, s.data
    );
    valid
}

// Only the specific keycap selector is absent at the pinned native ABI.
// Preserve all other codepoints, including the heart's VS16.
fn a3_expected_text(input: &str, ghostty: bool) -> String {
    if ghostty {
        input.replace("1️⃣", "1⃣")
    } else {
        input.to_owned()
    }
}

#[test]
fn ghostty_corpus_a3_sequences() {
    a3_sequences(&A3_SEQUENCES[..5]);
    a3_sequences(&A3_SEQUENCES[6..]);
}

#[test]
fn ghostty_corpus_a3_keycap_sequences() {
    a3_sequences(&A3_SEQUENCES[5..6]);
}

fn a3_sequences(sequences: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for (label, emoji) in sequences {
        let mut screens = pair(40, 4, 500);
        let input = format!("L{emoji}R");
        for chunk in input.as_bytes().chunks(3) {
            feed(&mut screens, chunk);
        }
        for (index, screen) in screens.iter().enumerate() {
            let s = screen.snapshot();
            let valid = a3_observe(label, index, &s);
            let last = s.cells.iter().find(|c| c.text == "R");
            if !valid
                || a3_row(&s, 0).trim_end() != a3_expected_text(&input, index == 1)
                || !s.data.contains(&a3_expected_text(&input, index == 1))
                || last.is_none_or(|c| s.cursor.col != c.col + c.width)
            {
                failures.push((label, index));
            }
        }
    }
    assert!(failures.is_empty(), "sequence text/geometry: {failures:?}");
}

#[test]
fn ghostty_corpus_a3_boundary_edits() {
    a3_boundary_edits(&A3_SEQUENCES[..5]);
    a3_boundary_edits(&A3_SEQUENCES[6..]);
}

#[test]
fn ghostty_corpus_a3_keycap_boundary_edits() {
    a3_boundary_edits(&A3_SEQUENCES[5..6]);
}

fn a3_boundary_edits(sequences: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for (label, emoji) in sequences {
        for (index, mut screen) in pair(40, 4, 500).into_iter().enumerate() {
            screen.process(format!("L{emoji}ABC").as_bytes());
            let before = screen.snapshot();
            a3_observe(&format!("{label}/before"), index, &before);
            let col = before.cells.iter().find(|c| c.text == "A").unwrap().col + 1;
            for (op, bytes, suffix) in [
                ("ICH", format!("\x1b[1;{col}H\x1b[@X"), "XABC"),
                ("DCH", format!("\x1b[1;{col}H\x1b[P"), "ABC"),
                ("overwrite", format!("\x1b[1;{col}HZ"), "ZBC"),
            ] {
                screen.process(bytes.as_bytes());
                let s = screen.snapshot();
                let valid = a3_observe(&format!("{label}/{op}"), index, &s);
                if !valid || a3_row(&s, 0).trim_end() != a3_expected_text(&format!("L{emoji}{suffix}"), index == 1) {
                    failures.push((label, index, op));
                }
            }
            // One fixed absolute column regardless of grapheme width.
            screen.process(b"\x1b[1;30H!");
            let s = screen.snapshot();
            let valid = a3_observe(&format!("{label}/CUP"), index, &s);
            if !valid
                || !s
                    .cells
                    .iter()
                    .any(|c| c.row == 0 && c.col == 29 && c.text == "!")
                || s.cursor.col != 30
            {
                failures.push((label, index, "CUP"));
            }
            // Overwrite the leading cell of the first complex sequence.
            // Remaining grapheme pieces depend on each native cell layout.
            screen.process(b"\x1b[1;2H#");
            let s = screen.snapshot();
            let valid = a3_observe(&format!("{label}/overwrite-start"), index, &s);
            if !valid
                || !s
                    .cells
                    .iter()
                    .any(|c| c.row == 0 && c.col == 1 && c.text == "#")
                || !s.cells.iter().any(|c| c.col == 29 && c.text == "!")
            {
                failures.push((label, index, "overwrite-start"));
            }
        }
    }
    assert!(failures.is_empty(), "boundary edits: {failures:?}");
}

#[test]
fn ghostty_corpus_a3_table() {
    a3_table("│AB    │");
}

#[test]
fn ghostty_corpus_a3_keycap_table() {
    a3_table("│1️⃣    │");
}

fn a3_table(last_row: &str) {
    let mut screens = pair(20, 5, 500);
    feed(
        &mut screens,
        format!("┌──────┐\r\n│AB    │\r\n│🇨🇳    │\r\n{last_row}").as_bytes(),
    );
    let mut failures = Vec::new();
    for (index, screen) in screens.iter_mut().enumerate() {
        let s = screen.snapshot();
        if !a3_observe("table/sequential", index, &s) {
            failures.push((index, "sequential geometry"));
        }
        let expected = ["┌──────┐", "│AB    │", "│🇨🇳    │", last_row];
        for (row, expected) in expected.iter().enumerate() {
            if a3_row(&s, row as i32).trim_end() != a3_expected_text(expected, index == 1) {
                failures.push((index, "sequential text"));
            }
        }
        screen.process(" \x1b[5;1H│🇨🇳\x1b[5;8H│".as_bytes());
        let s = screen.snapshot();
        if !a3_observe("table/fixed-CUP", index, &s)
            || !s
                .cells
                .iter()
                .any(|c| c.row == 4 && c.col == 7 && c.text == "│")
        {
            failures.push((index, "fixed boundary"));
        }
    }
    assert!(failures.is_empty(), "table: {failures:?}");
}

#[test]
fn ghostty_corpus_a3_soft_wrap_resize() {
    a3_soft_wrap_resize("甲👨‍👩‍👧‍👦A🇨🇳B❤️C👍🏽D1E👩🏽‍💻F乙");
}

#[test]
fn ghostty_corpus_a3_keycap_soft_wrap_resize() {
    a3_soft_wrap_resize("甲👨‍👩‍👧‍👦A🇨🇳B❤️C👍🏽D1️⃣E👩🏽‍💻F乙");
}

fn a3_soft_wrap_resize(unit: &str) {
    let input = unit.repeat(3);
    let mut screens = pair(12, 4, 500);
    feed(&mut screens, input.as_bytes());
    let mut failures = Vec::new();
    for (stage, cols) in [12, 24, 9, 12].into_iter().enumerate() {
        for (index, screen) in screens.iter_mut().enumerate() {
            if stage != 0 {
                screen.resize(cols, 4);
            }
            let s = screen.snapshot();
            let text = a3_buffer_text(screen);
            println!(
                "A3 reflow/{cols} engine={index} buffer={text:?} history={:?}",
                screen.primary_history()
            );
            if !a3_observe(&format!("reflow/{cols}"), index, &s) || text != a3_expected_text(&input, index == 1) {
                failures.push((cols, index, text));
            }
        }
    }
    assert!(failures.is_empty(), "reflow text/geometry: {failures:?}");
}

#[test]
fn ghostty_corpus_a3_clipped_wrap_observation() {
    let mut screens = pair(8, 4, 500);
    // No new retention oracle: track the exact visible prefix and counts
    // through the same shrink/raise boundary as the existing V2 fixtures.
    let input = "OLD😀123".repeat(3) + &"KEEP👍12".repeat(6);
    feed(&mut screens, input.as_bytes());
    for (index, screen) in screens.iter_mut().enumerate() {
        for (label, cols) in [
            ("initial", 8),
            ("clipped", 8),
            ("wider", 16),
            ("narrower", 8),
        ] {
            if label == "clipped" {
                screen.set_scrollback(2);
                screen.set_scrollback(500);
            } else if label != "initial" {
                screen.resize(cols, 4);
            }
            let s = screen.snapshot();
            let text = a3_buffer_text(screen);
            println!(
                "A3 clip/{label} engine={index} OLD={} KEEP={} buffer={text:?} history={:?}",
                text.matches("OLD").count(),
                text.matches("KEEP").count(),
                screen.primary_history()
            );
            assert!(a3_observe(&format!("clip/{label}"), index, &s));
        }
    }
}

#[test]
fn ghostty_corpus_a3_keyframe_replay() {
    a3_keyframe_replay(&[("wide-flags", 40, "A🇨🇳B🇺🇸C")], &[0, 1], &[0, 1]);
}

#[test]
fn ghostty_corpus_a3_keycap_keyframe_replay() {
    a3_keyframe_replay(
        &[
            ("wide", 40, "A👨‍👩‍👧‍👦B🇨🇳C1️⃣D❤️E👍🏽F"),
            ("tight-keycap", 8, "1234561️⃣Z\r\nNEXT"),
        ],
        &[0, 1],
        &[0, 1],
    );
}

#[test]
fn ghostty_corpus_a3_tight_keyframe_replay() {
    let cases = [("tight", 8, "12345🇨🇳Z\r\nNEXT")];
    a3_keyframe_replay(&cases, &[0], &[0, 1]);
    a3_keyframe_replay(&cases, &[1], &[0]);
}

#[test]
fn ghostty_corpus_a3_tight_keyframe_replay_wrap() {
    a3_keyframe_replay(&[("tight", 8, "12345🇨🇳Z\r\nNEXT")], &[1], &[1]);
}

fn a3_keyframe_replay(cases: &[(&str, usize, &str)], sources: &[usize], targets: &[usize]) {
    let mut failures = Vec::new();
    for &(label, cols, input) in cases {
        let mut source = pair(cols, 4, 500);
        feed(&mut source, input.as_bytes());
        for &src in sources {
            let screen = &source[src];
            let s = screen.snapshot();
            let expected = a3_text(&s);
            a3_observe(&format!("keyframe/{label}/source"), src, &s);
            if expected != a3_expected_text(&input.replace("\r\n", ""), src == 1) {
                failures.push((label, src, src, "source text"));
            }
            for &dst in targets {
                let mut target = pair(cols, 4, 500).into_iter().nth(dst).unwrap();
                target.process_replay(input.as_bytes());
                let raw = target.snapshot();
                let valid = a3_observe(&format!("raw/{label}/{src}->{dst}"), dst, &raw);
                if !valid
                    || raw != source[dst].snapshot()
                    || a3_text(&raw) != a3_expected_text(&input.replace("\r\n", ""), dst == 1)
                {
                    failures.push((label, src, dst, "raw replay"));
                }
                target.replace_with_keyframe(s.data.as_bytes());
                let after = target.snapshot();
                let valid = a3_observe(&format!("keyframe/{label}/{src}->{dst}"), dst, &after);
                diff(&format!("keyframe/{label}/{src}->{dst}"), &s, &after);
                let mut expected_snapshot = s.clone();
                if label == "tight" && src == 1 && dst == 1 {
                    assert_eq!(s.wrapped_rows, [true, false, false, false]);
                    expected_snapshot.wrapped_rows = vec![false; 4];
                }
                if !valid || a3_text(&after) != a3_expected_text(&expected, dst == 1)
                    || (src == dst && after != expected_snapshot) {
                    failures.push((label, src, dst, "keyframe"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "keyframe/replay: {failures:?}");
}

#[test]
fn ghostty_corpus_a3_baseline_roundtrip() {
    a3_baseline_roundtrip(
        "wide-flags",
        40,
        "H0🇨🇳Z\r\nH1👩🏽‍💻Z\r\nH2❤️Z\r\nH3👍🏽Z\r\nH4中文1Z\r\n12345🇺🇸Q\r\nEND",
    );
}

const A3_KEYCAP_BASELINE: &str =
    "H0🇨🇳Z\r\nH1👩🏽‍💻Z\r\nH2❤️Z\r\nH3👍🏽Z\r\nH4中文1️⃣Z\r\n12345🇺🇸Q\r\nEND";

#[test]
fn ghostty_corpus_a3_keycap_baseline_roundtrip() {
    a3_baseline_roundtrip("wide", 40, A3_KEYCAP_BASELINE);
}

#[test]
fn ghostty_corpus_a3_tight_baseline_roundtrip() {
    a3_baseline_roundtrip("tight", 8, A3_KEYCAP_BASELINE);
}

fn a3_baseline_roundtrip(label: &str, cols: usize, input: &str) {
    let mut failures = Vec::new();
    {
        let mut source = pair(cols, 4, 500);
        feed(&mut source, input.as_bytes());
        for (src, screen) in source.iter().enumerate() {
            let baseline = screen
                .baseline_snapshot_request(200000, 2000, None)
                .snapshot_with_integrity();
            let history = baseline.history.unwrap();
            let s = baseline.snapshot;
            let expected = a3_buffer_text(screen);
            println!(
                "A3 baseline/{label}/source engine={src} buffer={expected:?} history={:?}",
                history.data
            );
            a3_observe(&format!("baseline/{label}/source"), src, &s);
            if expected != a3_expected_text(&input.replace("\r\n", ""), src == 1) {
                failures.push((label, src, src, expected.clone()));
            }
            for (dst, mut target) in pair(cols, 4, 500).into_iter().enumerate() {
                target.rebuild_from_baseline(
                    history.data.as_bytes(),
                    s.data.as_bytes(),
                    &s.wrapped_rows,
                );
                let after = target.snapshot();
                let text = a3_buffer_text(&target);
                println!(
                    "A3 baseline/{label}/{src}->{dst} buffer={text:?} history={:?}",
                    target.primary_history()
                );
                let valid = a3_observe(&format!("baseline/{label}/{src}->{dst}"), dst, &after);
                diff(&format!("baseline/{label}/{src}->{dst}"), &s, &after);
                let mut expected_text = a3_expected_text(&expected, dst == 1);
                if label == "tight" {
                    match (src, dst) {
                        (0, 1) => {
                            expected_text = expected_text.replace("H3👍🏽Z", "H3👍🏽ZH3👍🏽Z").replace("12345🇺🇸Q", "12345🇺");
                            assert_eq!((s.total_lines, after.total_lines), (8, 9));
                        }
                        (1, 0) => {
                            expected_text = expected_text.replace("H3👍🏽Z", "");
                            assert_eq!((s.total_lines, after.total_lines), (9, 8));
                        }
                        _ => {}
                    }
                }
                if !valid
                    || text != expected_text
                    || (src == dst
                        && (after != s || target.primary_history() != screen.primary_history()))
                {
                    failures.push((label, src, dst, text));
                }
            }
        }
    }
    assert!(failures.is_empty(), "baseline restoration: {failures:?}");
}

#[test]
fn ghostty_corpus_a3_tight_keyframe_text() {
    let mut screens = pair(8, 4, 500);
    let input = "12345🇨🇳Z\r\nNEXT";
    feed(&mut screens, input.as_bytes());
    let source = screens[0].snapshot();
    screens[1].replace_with_keyframe(source.data.as_bytes());
    let restored = screens[1].snapshot();
    assert!(a3_observe("tight-keyframe-text", 1, &restored));
    assert_eq!(a3_text(&restored), input.replace("\r\n", ""));
    screens[1].process(b"\r\nold1\r\nold2\r\nold3\r\nold4");
    let history = screens[1].primary_history();
    screens[1].replace_visible_with_keyframe(source.data.as_bytes());
    let visible = screens[1].snapshot();
    assert_eq!(a3_text(&visible), input.replace("\r\n", ""));
    assert_eq!(screens[1].primary_history(), history);
}

#[test]
fn ghostty_corpus_a3_tight_keyframe_wrap() {
    let mut screens = pair(8, 4, 500);
    feed(&mut screens, "12345🇨🇳Z\r\nNEXT".as_bytes());
    let source = screens[1].snapshot();
    assert_eq!(source.wrapped_rows, [true, false, false, false]);
    let mut hard = pair(8, 4, 500);
    hard[1].process("12345🇨\x1b[2;1H🇳Z\x1b[3;1HNEXT".as_bytes());
    let hard = hard[1].snapshot();
    println!("A3 wrap ambiguity: soft={:?} hard={:?} same_data={}", source.wrapped_rows, hard.wrapped_rows, source.data == hard.data);
    assert_eq!(hard.data, source.data);
    assert_ne!(hard.wrapped_rows, source.wrapped_rows);
    assert_eq!(hard.wrapped_rows, [false; 4]);
    screens[1].replace_with_keyframe(source.data.as_bytes());
    let mut expected = source;
    expected.wrapped_rows = vec![false; 4];
    assert_eq!(screens[1].snapshot(), expected);
}

#[test]
fn ghostty_corpus_a3_tight_baseline_text() {
    let input = "H0🇨🇳Z\r\nH1👩🏽‍💻Z\r\nH2❤️Z\r\nH3👍🏽Z\r\nH4中文Z\r\n12345🇺🇸Q\r\nEND";
    let mut source = pair(8, 4, 500);
    feed(&mut source, input.as_bytes());
    let mut failures = Vec::new();
    for (src, screen) in source.iter().enumerate() {
        let baseline = screen.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
        let history = baseline.history.unwrap();
        let snapshot = baseline.snapshot;
        for (dst, mut target) in pair(8, 4, 500).into_iter().enumerate() {
            target.process_replay(history.data.as_bytes());
            let replay = a3_buffer_text(&target);
            println!("A3 baseline probe {src}->{dst}: compact={:?} replay={replay:?} lines={} source_lines={}", history.data, target.snapshot().total_lines, snapshot.total_lines);
            assert_eq!(replay, input.replace("\r\n", ""));
            target.rebuild_from_baseline(history.data.as_bytes(), snapshot.data.as_bytes(), &snapshot.wrapped_rows);
            let actual = a3_buffer_text(&target);
            println!("A3 baseline rebuilt {src}->{dst}: buffer={actual:?}");
            assert_eq!(snapshot.total_lines, if src == 0 { 8 } else { 9 });
            assert_eq!(target.snapshot().total_lines, if dst == 0 { 8 } else { 9 });
            let expected = match (src, dst) {
                (0, 1) => input.replace("\r\n", "").replace("H3👍🏽Z", "H3👍🏽ZH3👍🏽Z").replace("12345🇺🇸Q", "12345🇺"),
                (1, 0) => input.replace("\r\n", "").replace("H3👍🏽Z", ""),
                _ => input.replace("\r\n", ""),
            };
            if actual != expected {
                failures.push((src, dst, actual));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
