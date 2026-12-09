//! Inline images through the whole screen, with the exact sequences pi-tui
//! emits. pi-tui decides image support from the environment and then sends
//! `ESC _ G a=T,f=100,q=2,C=1,c=<cols>,r=<rows>,i=<id>;<base64> ESC \`, chunked
//! with `m=1` / `m=0` past 4096 base64 characters, and re-places scrolled lines
//! with `a=p`. A subset that dropped `c`/`r` dropped every one of those.

use codux_terminal_core::{HeadlessTerminalScreen, TerminalImageFit};

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

fn pi_sequence(id: u32, cols: u32, rows: u32) -> String {
    format!("\x1b_Ga=T,f=100,q=2,C=1,c={cols},r={rows},i={id};{PNG}\x1b\\")
}

#[test]
fn pi_inline_image_is_placed_at_the_emitting_cursor() {
    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    screen.process(b"$ pi\r\n");
    screen.process(pi_sequence(12345, 4, 2).as_bytes());
    screen.process(b"after");

    let snapshot = screen.snapshot();
    assert_eq!(snapshot.images.len(), 1, "pi's inline image must survive");
    let image = &snapshot.images[0];
    // The display size in cells comes from `c` / `r`.
    assert_eq!((image.cols, image.rows), (4, 2));
    assert_eq!(image.fit, TerminalImageFit::Scale);
    // No source rectangle was declared, so the whole image is drawn.
    assert_eq!(
        (image.source_x, image.source_y, image.source_width, image.source_height),
        (0, 0, 1, 1)
    );
    assert_eq!(image.row, 1, "the image anchors at the emitting cursor row");
    // An overlay reserves no rows: the text after it stays on the same row.
    let after = snapshot.cells.iter().find(|cell| cell.text == "a");
    assert_eq!(after.map(|cell| cell.row), Some(1));
    // The payload never reached the grid.
    assert!(!snapshot.data.contains("iVBOR"));
}

#[test]
fn pi_chunked_inline_image_keeps_its_display_size() {
    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    let control = "a=T,f=100,q=2,C=1,c=3,r=1,i=77";
    let (head, tail) = PNG.split_at(12);
    screen.process(format!("\x1b_G{control},m=1;{head}\x1b\\").as_bytes());
    assert!(screen.snapshot().images.is_empty(), "an unfinished transfer places nothing");
    screen.process(format!("\x1b_Gm=0;{tail}\x1b\\").as_bytes());

    let snapshot = screen.snapshot();
    assert_eq!(snapshot.images.len(), 1);
    assert_eq!((snapshot.images[0].cols, snapshot.images[0].rows), (3, 1));
    assert_eq!(snapshot.images[0].fit, TerminalImageFit::Scale);
}

#[test]
fn pi_scrollback_replacement_reuses_the_transmitted_image() {    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    screen.process(b"line\r\n");
    screen.process(pi_sequence(9, 2, 2).as_bytes());
    assert_eq!(screen.snapshot().images.len(), 1);

    // pi-tui rewrites a scrolled image line into a placement command that
    // keeps the display controls and carries no payload.
    screen.process(b"\x1b_Ga=p,q=2,C=1,c=2,r=2,i=9\x1b\\");
    let snapshot = screen.snapshot();
    assert_eq!(snapshot.images.len(), 2, "the re-placed image is a new placement");
    assert!(snapshot.images.iter().all(|image| image.fit == TerminalImageFit::Scale));
}

/// pi-tui wraps every render in `ESC [ ? 2026 h` / `ESC [ ? 2026 l`. A VT
/// parser that honours synchronized updates holds those bytes back, so the
/// grid cursor is still the previous frame's cursor while the image command
/// is in flight. The image must anchor where the program has moved the cursor
/// inside the frame, not where the last frame ended.
#[test]
fn pi_inline_image_inside_a_synchronized_frame_anchors_at_the_live_cursor() {
    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    screen.process(b"$ pi\r\n");

    // One frame: reserve two rows, move back up to the first one, place.
    screen.process(b"\x1b[?2026h\r\n\r\n\x1b[1A");
    screen.process(pi_sequence(12345, 4, 2).as_bytes());
    screen.process(b"\x1b[1B\x1b[?2026l");

    let snapshot = screen.snapshot();
    assert_eq!(snapshot.images.len(), 1, "pi's inline image must survive");
    assert_eq!(
        snapshot.images[0].row, 2,
        "the image anchors at the cursor reached inside the frame, not the previous frame's cursor"
    );
}

/// The same frame after the spinner line above the image changed: pi-tui
/// deletes the image by id and re-transmits it, still inside one frame.
#[test]
fn pi_redraw_inside_a_synchronized_frame_keeps_the_image_on_its_line() {
    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    screen.process(b"$ pi\r\n");
    screen.process(b"\x1b[?2026h\r\n\r\n\x1b[1A");
    screen.process(pi_sequence(12345, 4, 2).as_bytes());
    screen.process(b"\x1b[1B\x1b[?2026l");
    assert_eq!(screen.snapshot().images.len(), 1);

    // A later frame: scroll two lines, rewrite the image line in place.
    screen.process(b"\x1b[?2026h\r\n\r\n\x1b[2A\x1b_Ga=d,d=I,i=12345,q=2\x1b\\");
    screen.process(pi_sequence(12345, 4, 2).as_bytes());
    screen.process(b"\x1b[2B\x1b[?2026l");

    let snapshot = screen.snapshot();
    assert_eq!(snapshot.images.len(), 1, "the redrawn image must be placed once");
    assert_eq!(
        snapshot.images[0].row, 3,
        "the redrawn image follows the scrolled line, not the previous frame's cursor"
    );
}

/// A prompt mark inside a frame records the line the program has reached.
#[test]
fn prompt_mark_inside_a_synchronized_frame_records_the_live_line() {
    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    screen.process(b"$ pi\r\n");
    screen.process(b"\x1b[?2026h\r\n\r\n\x1b]133;A\x1b[?2026l");
    assert_eq!(screen.snapshot().prompt_marks, vec![3]);
}

/// `a=d,d=a` deletes placements and keeps the image data, so pi-tui's
/// fullscreen redraw can re-place the same image with `a=p`. `a=d,d=A`
/// deletes the images themselves.
#[test]
fn deleting_all_placements_keeps_the_image_for_a_later_put() {
    let mut screen = HeadlessTerminalScreen::new(20, 6, 20);
    screen.process(b"line\r\n");
    screen.process(pi_sequence(9, 2, 2).as_bytes());
    assert_eq!(screen.snapshot().images.len(), 1);

    screen.process(b"\x1b_Ga=d,d=a,q=2\x1b\\");
    assert!(
        screen.snapshot().images.is_empty(),
        "every placement is gone"
    );

    screen.process(b"\x1b_Ga=p,q=2,C=1,c=2,r=2,i=9\x1b\\");
    let snapshot = screen.snapshot();
    assert_eq!(
        snapshot.images.len(),
        1,
        "the stored image is still available to a placement"
    );
    assert_eq!((snapshot.images[0].cols, snapshot.images[0].rows), (2, 2));

    screen.process(b"\x1b_Ga=d,d=A,q=2\x1b\\");
    assert!(
        screen.snapshot().images.is_empty(),
        "deleting all images drops their placements too"
    );
    screen.process(b"\x1b_Ga=p,q=2,C=1,c=2,r=2,i=9\x1b\\");
    assert!(
        screen.snapshot().images.is_empty(),
        "a deleted image cannot be placed again"
    );
}
