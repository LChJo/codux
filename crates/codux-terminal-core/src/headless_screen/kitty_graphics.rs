//! Kitty graphics protocol subset, shared by every VT engine.
//!
//! The APC payload is intercepted before it reaches the VT parser, exactly
//! like the OSC 1337 inline-image path, so both backends behave the same and
//! no image bytes are stored twice.
//!
//! Supported subset: direct (base64) transmission only, `a=t` / `a=T` /
//! `a=p` / `a=d`, chunked transfers (`m=1`), `f=24` / `f=32` / `f=100`,
//! placement keys `i` `I` `p` `z` `x` `y` `w` `h` `X` `Y` `c` `r`. File,
//! temporary-file and shared-memory media are never opened. `x`/`y`/`w`/`h`
//! crop a source rectangle in pixels, `X`/`Y` offset inside the anchor cell
//! and `c`/`r` size the placement in cells. Virtual (`U`) and relative
//! (`P`/`Q`/`H`/`V`) placements, animation frames and capability queries are
//! dropped silently: the protocol is never answered, so a program that probes
//! for support never sees a terminal that claims unimplemented capabilities.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose};

use super::TerminalScreenImage;

/// APC introducer of the graphics protocol.
pub(crate) const KITTY_PREFIX: &[u8] = b"\x1b_G";

/// Encoded bytes accepted for a single APC command.
const CAPTURE_MAX: usize = 32 * 1024 * 1024;
/// Encoded payload accepted across the chunks of one transfer.
const TRANSFER_MAX: usize = 32 * 1024 * 1024;
/// Control data longer than this is not a graphics command we understand.
const CONTROL_MAX: usize = 4096;
const MAX_CONTROL_KEYS: usize = 64;
const MAX_IMAGES: usize = 32;
const MAX_PLACEMENTS: usize = 128;
const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_ROWS: usize = 500;
/// Keeps kitty snapshot ids disjoint from the OSC 1337 id space; the desktop
/// renderer caches decoded images by id.
const ID_BASE: u64 = 1 << 32;

/// How the stored image bytes are encoded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerminalImageFormat {
    /// A container the renderer decodes (PNG/JPEG/GIF/WebP...).
    #[default]
    Encoded,
    /// `width * height * 4` bytes, row-major, RGBA.
    Rgba,
    /// `width * height * 3` bytes, row-major, RGB.
    Rgb,
}

/// How the renderer maps pixels into the placement's cell box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerminalImageFit {
    /// Aspect-fit and centre inside the box (iTerm2 reserved rows).
    #[default]
    Contain,
    /// Draw at native pixel size from the box origin, clipped to the box
    /// (kitty placement without `c`/`r`: no reserved rows, no cursor movement).
    Pixel,
    /// Stretch the source rectangle over the whole cell box (kitty placement
    /// with `c` and/or `r`).
    Scale,
}

/// Grid and cursor state a command needs when it completes.
pub(crate) struct KittyContext {
    /// Cursor position in absolute buffer coordinates.
    pub(crate) cursor_line: usize,
    pub(crate) cursor_col: usize,
    pub(crate) alt_screen: bool,
    pub(crate) cols: usize,
    pub(crate) rows: usize,
    pub(crate) cell_width: u32,
    pub(crate) cell_height: u32,
}

#[derive(Clone, Debug)]
struct KittyImage {
    internal_id: u64,
    kitty_id: Option<u32>,
    kitty_number: Option<u32>,
    format: TerminalImageFormat,
    pixel_width: u32,
    pixel_height: u32,
    data: Arc<Vec<u8>>,
}

#[derive(Clone, Copy, Debug)]
struct KittyPlacement {
    image: u64,
    placement_id: u32,
    line: usize,
    col: usize,
    rows: usize,
    cols: usize,
    source_x: u32,
    source_y: u32,
    source_width: u32,
    source_height: u32,
    offset_x: u32,
    offset_y: u32,
    z_index: i32,
    alt_screen: bool,
    sequence: u64,
    fit: TerminalImageFit,
}

struct KittyTransfer {
    control: Vec<(String, String)>,
    payload: Vec<u8>,
    overflowed: bool,
}

/// Image store, placement list and in-flight parser state.
pub(crate) struct KittyGraphics {
    images: Vec<KittyImage>,
    placements: Vec<KittyPlacement>,
    capture: Option<Vec<u8>>,
    capture_overflowed: bool,
    transfer: Option<KittyTransfer>,
    next_internal_id: u64,
    next_sequence: u64,
}

impl Default for KittyGraphics {
    fn default() -> Self {
        Self {
            images: Vec::new(),
            placements: Vec::new(),
            capture: None,
            capture_overflowed: false,
            transfer: None,
            next_internal_id: ID_BASE,
            next_sequence: 0,
        }
    }
}

impl KittyGraphics {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// True while an APC command spans feed chunks.
    pub(crate) fn capturing(&self) -> bool {
        self.capture.is_some()
    }

    /// The caller has already consumed [`KITTY_PREFIX`].
    pub(crate) fn begin_capture(&mut self) {
        self.capture = Some(Vec::new());
        self.capture_overflowed = false;
    }

    /// Consume bytes up to and including the ST terminator. Returns the index
    /// just past the terminator, or `data.len()` when the command continues
    /// into the next feed. The payload never reaches the VT parser.
    pub(crate) fn continue_capture(&mut self, data: &[u8], from: usize, ctx: &KittyContext) -> usize {
        // Terminator split across feeds: buffered trailing ESC + leading '\'.
        if from < data.len()
            && data[from] == b'\\'
            && self
                .capture
                .as_ref()
                .is_some_and(|buffer| buffer.last() == Some(&0x1b))
        {
            if let Some(buffer) = self.capture.as_mut() {
                buffer.pop();
            }
            self.finish_command(ctx);
            return from + 1;
        }

        let mut index = from;
        while index < data.len() {
            if data[index] == 0x1b && data.get(index + 1) == Some(&b'\\') {
                self.append(&data[from..index]);
                self.finish_command(ctx);
                return index + 2;
            }
            index += 1;
        }
        self.append(&data[from..]);
        data.len()
    }

    fn append(&mut self, bytes: &[u8]) {
        let Some(buffer) = self.capture.as_mut() else {
            return;
        };
        if self.capture_overflowed || buffer.len() + bytes.len() > CAPTURE_MAX {
            self.capture_overflowed = true;
            buffer.clear();
            // Keep only a possible trailing ESC for terminator detection.
            if bytes.last() == Some(&0x1b) {
                buffer.push(0x1b);
            }
            return;
        }
        buffer.extend_from_slice(bytes);
    }

    fn finish_command(&mut self, ctx: &KittyContext) {
        let buffer = self.capture.take().unwrap_or_default();
        let overflowed = std::mem::take(&mut self.capture_overflowed);
        if overflowed {
            // A truncated command cannot be trusted; drop any pending transfer.
            self.transfer = None;
            return;
        }

        let (control, payload) = match buffer.iter().position(|byte| *byte == b';') {
            Some(colon) => (&buffer[..colon], &buffer[colon + 1..]),
            None => (&buffer[..], &[][..]),
        };
        let keys = parse_control(control);
        if keys.is_empty() && payload.is_empty() {
            return;
        }
        let more = keys
            .iter()
            .any(|(key, value)| key == "m" && value == "1");
        // A chunk of a running transfer carries only `m` (and optionally the
        // quiet level); anything else starts a new command.
        let continuation = self.transfer.is_some()
            && keys
                .iter()
                .all(|(key, _)| key == "m" || key == "q");

        if continuation {
            if let Some(transfer) = self.transfer.as_mut() {
                if transfer.overflowed || transfer.payload.len() + payload.len() > TRANSFER_MAX {
                    transfer.overflowed = true;
                    transfer.payload.clear();
                } else {
                    transfer.payload.extend_from_slice(payload);
                }
                if more {
                    return;
                }
            }
            let Some(transfer) = self.transfer.take() else {
                return;
            };
            if transfer.overflowed {
                return;
            }
            self.apply(&transfer.control, &transfer.payload, ctx);
            return;
        }

        self.transfer = None;
        if more {
            self.transfer = Some(KittyTransfer {
                control: keys,
                payload: payload.to_vec(),
                overflowed: false,
            });
            return;
        }
        self.apply(&keys, payload, ctx);
    }

    fn apply(&mut self, keys: &[(String, String)], payload: &[u8], ctx: &KittyContext) {
        match value(keys, "a").unwrap_or("t") {
            "t" => self.transmit(keys, payload, false, ctx),
            "T" => self.transmit(keys, payload, true, ctx),
            "p" => self.put(keys, ctx),
            "d" => self.delete(keys),
            // Queries, animation frames and composition are not implemented
            // and are never answered.
            _ => {}
        }
    }

    fn transmit(
        &mut self,
        keys: &[(String, String)],
        payload: &[u8],
        place: bool,
        ctx: &KittyContext,
    ) {
        // Only the direct medium: file, temp-file and shared-memory media
        // would mean opening something the terminal did not create.
        if value(keys, "t").unwrap_or("d") != "d" {
            return;
        }
        let format = match value(keys, "f").unwrap_or("32") {
            "24" => TerminalImageFormat::Rgb,
            "32" => TerminalImageFormat::Rgba,
            "100" => TerminalImageFormat::Encoded,
            _ => return,
        };
        let Some(data) = decode_base64(payload) else {
            return;
        };
        let (pixel_width, pixel_height) = match format {
            TerminalImageFormat::Encoded => match imagesize::blob_size(&data) {
                Ok(size) if size.width > 0 && size.height > 0 => {
                    (size.width as u32, size.height as u32)
                }
                _ => return,
            },
            _ => {
                let (Some(width), Some(height)) = (number(keys, "s"), number(keys, "v")) else {
                    return;
                };
                let channels = if format == TerminalImageFormat::Rgba {
                    4
                } else {
                    3
                };
                let expected = width as usize * height as usize * channels;
                if width == 0 || height == 0 || data.len() != expected {
                    return;
                }
                (width, height)
            }
        };

        let kitty_id = number(keys, "i");
        let kitty_number = number(keys, "I");
        // Re-using an id replaces the previous image and its placements.
        if let Some(existing) = self
            .images
            .iter()
            .find(|image| {
                (kitty_id.is_some() && image.kitty_id == kitty_id)
                    || (kitty_number.is_some() && image.kitty_number == kitty_number)
            })
            .map(|image| image.internal_id)
        {
            self.remove_image(existing);
        }

        let internal_id = self.next_internal_id;
        self.next_internal_id += 1;
        self.images.push(KittyImage {
            internal_id,
            kitty_id,
            kitty_number,
            format,
            pixel_width,
            pixel_height,
            data: Arc::new(data),
        });
        self.enforce_budget();
        if place && self.images.iter().any(|image| image.internal_id == internal_id) {
            self.place(internal_id, keys, ctx);
        }
    }

    fn put(&mut self, keys: &[(String, String)], ctx: &KittyContext) {
        let Some(image) = self.lookup(keys) else {
            return;
        };
        self.place(image, keys, ctx);
    }

    fn place(&mut self, image_id: u64, keys: &[(String, String)], ctx: &KittyContext) {
        // Virtual and relative placements move the image somewhere the grid
        // cannot express; showing it at the cursor instead would mislead.
        if keys
            .iter()
            .any(|(key, _)| matches!(key.as_str(), "U" | "P" | "Q" | "H" | "V"))
        {
            return;
        }
        let Some(image) = self
            .images
            .iter()
            .find(|image| image.internal_id == image_id)
        else {
            return;
        };
        if ctx.cursor_col >= ctx.cols {
            return;
        }
        // `x`/`y`/`w`/`h` crop a source rectangle in pixels. An empty or
        // out-of-bounds rectangle is not something to guess at.
        let source_x = number(keys, "x").unwrap_or(0);
        let source_y = number(keys, "y").unwrap_or(0);
        if source_x >= image.pixel_width || source_y >= image.pixel_height {
            return;
        }
        let source_width = number(keys, "w")
            .unwrap_or(image.pixel_width)
            .min(image.pixel_width - source_x);
        let source_height = number(keys, "h")
            .unwrap_or(image.pixel_height)
            .min(image.pixel_height - source_y);
        if source_width == 0 || source_height == 0 {
            return;
        }
        let cell_width = ctx.cell_width.max(1);
        let cell_height = ctx.cell_height.max(1);
        // `c`/`r` size the placement in cells; with only one of them the other
        // follows from the source rectangle's aspect ratio, like kitty.
        let cell_cols = number(keys, "c").filter(|cells| *cells > 0);
        let cell_rows = number(keys, "r").filter(|rows| *rows > 0);
        let (cols, rows, fit) = match (cell_cols, cell_rows) {
            (None, None) => (
                source_width.div_ceil(cell_width) as usize,
                source_height.div_ceil(cell_height) as usize,
                TerminalImageFit::Pixel,
            ),
            (Some(cols), Some(rows)) => (cols as usize, rows as usize, TerminalImageFit::Scale),
            (Some(cols), None) => (
                cols as usize,
                aspect_cells(source_width, source_height, cols, cell_width, cell_height, true),
                TerminalImageFit::Scale,
            ),
            (None, Some(rows)) => (
                aspect_cells(source_width, source_height, rows, cell_width, cell_height, false),
                rows as usize,
                TerminalImageFit::Scale,
            ),
        };
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        self.placements.push(KittyPlacement {
            image: image_id,
            placement_id: number(keys, "p").unwrap_or(0),
            line: ctx.cursor_line,
            col: ctx.cursor_col,
            rows: rows.clamp(1, MAX_ROWS),
            cols: cols.clamp(1, ctx.cols.max(1)),
            source_x,
            source_y,
            source_width,
            source_height,
            offset_x: number(keys, "X").unwrap_or(0),
            offset_y: number(keys, "Y").unwrap_or(0),
            z_index: value(keys, "z")
                .and_then(|raw| raw.parse::<i32>().ok())
                .unwrap_or(0),
            alt_screen: ctx.alt_screen,
            sequence,
            fit,
        });
        self.enforce_budget();
    }

    fn delete(&mut self, keys: &[(String, String)]) {
        match value(keys, "d").unwrap_or("a") {
            // Every placement, with the images kept for a later `a=p`.
            "a" => self.placements.clear(),
            // Every image, with the placements that used them.
            "A" => {
                self.images.clear();
                self.placements.clear();
            }
            "i" | "I" => {
                if let Some(image) = self.lookup(keys) {
                    self.remove_image(image);
                }
            }
            "p" => {
                let Some(image) = self.lookup(keys) else {
                    return;
                };
                let placement_id = number(keys, "p").unwrap_or(0);
                self.placements
                    .retain(|placement| !(placement.image == image && placement.placement_id == placement_id));
            }
            "z" => {
                let Some(z_index) = value(keys, "z").and_then(|raw| raw.parse::<i32>().ok())
                else {
                    return;
                };
                self.placements
                    .retain(|placement| placement.z_index != z_index);
            }
            _ => {}
        }
    }

    fn lookup(&self, keys: &[(String, String)]) -> Option<u64> {
        if let Some(id) = number(keys, "i") {
            return self
                .images
                .iter()
                .find(|image| image.kitty_id == Some(id))
                .map(|image| image.internal_id);
        }
        let number = number(keys, "I")?;
        self.images
            .iter()
            .find(|image| image.kitty_number == Some(number))
            .map(|image| image.internal_id)
    }

    fn remove_image(&mut self, internal_id: u64) {
        self.images.retain(|image| image.internal_id != internal_id);
        self.placements
            .retain(|placement| placement.image != internal_id);
    }

    /// Newest images win; a preview-heavy session cannot grow unbounded.
    fn enforce_budget(&mut self) {
        while self.images.len() > MAX_IMAGES || self.total_bytes() > MAX_TOTAL_BYTES {
            if self.images.is_empty() {
                break;
            }
            let evicted = self.images.remove(0).internal_id;
            self.placements
                .retain(|placement| placement.image != evicted);
        }
        while self.placements.len() > MAX_PLACEMENTS {
            self.placements.remove(0);
        }
    }

    fn total_bytes(&self) -> usize {
        self.images.iter().map(|image| image.data.len()).sum()
    }

    /// Placements intersecting the viewport, bottom-to-top paint order.
    pub(crate) fn viewport(
        &mut self,
        total_lines: usize,
        rows: usize,
        display_offset: usize,
        alt_active: bool,
    ) -> Vec<TerminalScreenImage> {
        // Placements on the inactive screen and those scrolled out of the
        // retained buffer are gone for good.
        self.placements
            .retain(|placement| placement.line < total_lines && placement.alt_screen == alt_active);
        let viewport_top = (total_lines - rows.min(total_lines)) as i64 - display_offset as i64;
        let mut visible: Vec<(i32, u64, KittyPlacement, TerminalImageFormat, u32, u32)> =
            Vec::new();
        for placement in &self.placements {
            let row = placement.line as i64 - viewport_top;
            if row + placement.rows as i64 <= 0 || row >= rows as i64 {
                continue;
            }
            let Some(image) = self
                .images
                .iter()
                .find(|image| image.internal_id == placement.image)
            else {
                continue;
            };
            visible.push((
                row as i32,
                placement.sequence,
                *placement,
                image.format,
                image.pixel_width,
                image.pixel_height,
            ));
        }
        visible.sort_by_key(|(_, sequence, placement, ..)| (placement.z_index, *sequence));
        visible
            .into_iter()
            .map(|(row, _, placement, format, pixel_width, pixel_height)| {
                let data = self
                    .images
                    .iter()
                    .find(|image| image.internal_id == placement.image)
                    .map(|image| image.data.clone())
                    .unwrap_or_default();
                TerminalScreenImage {
                    id: placement.image,
                    row,
                    col: placement.col,
                    rows: placement.rows,
                    cols: placement.cols,
                    data,
                    format,
                    pixel_width,
                    pixel_height,
                    source_x: placement.source_x,
                    source_y: placement.source_y,
                    source_width: placement.source_width,
                    source_height: placement.source_height,
                    offset_x: placement.offset_x,
                    offset_y: placement.offset_y,
                    z_index: placement.z_index,
                    fit: placement.fit,
                }
            })
            .collect()
    }
}

/// Cells the other axis needs so the source rectangle keeps its aspect ratio
/// when only one of `c` / `r` is given. `horizontal` means the given cell count
/// spans the width.
fn aspect_cells(
    source_width: u32,
    source_height: u32,
    cells: u32,
    cell_width: u32,
    cell_height: u32,
    horizontal: bool,
) -> usize {
    let (source_across, source_along, cell_across, cell_along) = if horizontal {
        (
            u64::from(source_width),
            u64::from(source_height),
            u64::from(cell_width),
            u64::from(cell_height),
        )
    } else {
        (
            u64::from(source_height),
            u64::from(source_width),
            u64::from(cell_height),
            u64::from(cell_width),
        )
    };
    // Pixels the other axis covers at the scale that fits `cells` across.
    let pixels = source_along * u64::from(cells) * cell_across;
    (pixels.div_ceil(source_across * cell_along)).max(1) as usize
}

fn parse_control(control: &[u8]) -> Vec<(String, String)> {
    if control.len() > CONTROL_MAX {
        return Vec::new();
    }
    let mut keys = Vec::new();
    for pair in control.split(|byte| *byte == b',') {
        if keys.len() >= MAX_CONTROL_KEYS {
            break;
        }
        let Some(separator) = pair.iter().position(|byte| *byte == b'=') else {
            continue;
        };
        let key = String::from_utf8_lossy(&pair[..separator]).into_owned();
        let value = String::from_utf8_lossy(&pair[separator + 1..]).into_owned();
        if key.is_empty() {
            continue;
        }
        keys.push((key, value));
    }
    keys
}

fn value<'a>(keys: &'a [(String, String)], key: &str) -> Option<&'a str> {
    keys.iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

fn number(keys: &[(String, String)], key: &str) -> Option<u32> {
    value(keys, key)?.parse::<u32>().ok()
}

fn decode_base64(payload: &[u8]) -> Option<Vec<u8>> {
    let compact: Vec<u8> = payload
        .iter()
        .copied()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    general_purpose::STANDARD.decode(compact).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> KittyContext {
        KittyContext {
            cursor_line: 4,
            cursor_col: 2,
            alt_screen: false,
            cols: 20,
            rows: 6,
            cell_width: 10,
            cell_height: 20,
        }
    }

    fn feed(kitty: &mut KittyGraphics, sequence: &[u8], ctx: &KittyContext) {
        let start = sequence
            .windows(KITTY_PREFIX.len())
            .position(|window| window == KITTY_PREFIX)
            .expect("kitty prefix");
        kitty.begin_capture();
        let end = kitty.continue_capture(sequence, start + KITTY_PREFIX.len(), ctx);
        assert_eq!(end, sequence.len(), "command should terminate inside one feed");
    }

    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

    #[test]
    fn transmit_and_display_places_a_png_at_the_cursor() {
        let mut kitty = KittyGraphics::new();
        let sequence = format!("\x1b_Ga=T,f=100,i=7;{PNG}\x1b\\");
        feed(&mut kitty, sequence.as_bytes(), &context());

        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        let image = &visible[0];
        // total_lines 10 / rows 6 puts the viewport top at line 4.
        assert_eq!((image.row, image.col), (0, 2));
        assert_eq!((image.cols, image.rows), (1, 1));
        assert_eq!(image.format, TerminalImageFormat::Encoded);
        assert_eq!((image.pixel_width, image.pixel_height), (1, 1));
        assert_eq!(image.fit, TerminalImageFit::Pixel);
        assert!(image.id >= ID_BASE, "ids stay disjoint from OSC 1337");
    }

    #[test]
    fn chunked_transfer_uses_the_first_chunk_control_data() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=100,i=9,m=1;{}\x1b\\", &PNG[..12]).as_bytes(),
            &ctx,
        );
        assert!(kitty.viewport(10, 6, 0, false).is_empty());
        feed(
            &mut kitty,
            format!("\x1b_Gm=0;{}\x1b\\", &PNG[12..]).as_bytes(),
            &ctx,
        );
        assert_eq!(kitty.viewport(10, 6, 0, false).len(), 1);
    }

    #[test]
    fn raw_rgba_requires_matching_dimensions() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        let payload = general_purpose::STANDARD.encode([1u8; 2 * 2 * 4]);
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=32,s=2,v=2,i=1;{payload}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].format, TerminalImageFormat::Rgba);
        assert_eq!((visible[0].cols, visible[0].rows), (1, 1));

        // A short payload is not a partial image.
        let mut broken = KittyGraphics::new();
        feed(
            &mut broken,
            format!("\x1b_Ga=T,f=32,s=4,v=4,i=1;{payload}\x1b\\").as_bytes(),
            &ctx,
        );
        assert!(broken.viewport(10, 6, 0, false).is_empty());
    }

    #[test]
    fn non_direct_media_and_unsupported_placements_are_ignored() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        for sequence in [
            format!("\x1b_Ga=T,t=f,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=T,t=s,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=T,f=100,U=1,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=T,f=100,P=1,Q=1,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=T,f=100,H=1,V=1,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=q,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=T,f=99,i=1;{PNG}\x1b\\"),
            // An empty source rectangle has nothing to draw.
            format!("\x1b_Ga=T,f=100,x=4,i=1;{PNG}\x1b\\"),
            format!("\x1b_Ga=T,f=100,w=0,i=1;{PNG}\x1b\\"),
        ] {
            feed(&mut kitty, sequence.as_bytes(), &ctx);
        }
        assert!(kitty.viewport(10, 6, 0, false).is_empty());
    }

    #[test]
    fn cell_sized_placement_scales_the_source_rectangle() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        // The sequence pi-tui emits: display size in cells, no cursor move.
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=100,q=2,C=1,c=4,r=2,i=1;{PNG}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        let image = &visible[0];
        assert_eq!((image.cols, image.rows), (4, 2));
        assert_eq!(image.fit, TerminalImageFit::Scale);
        assert_eq!(
            (image.source_x, image.source_y, image.source_width, image.source_height),
            (0, 0, 1, 1),
            "an undeclared source rectangle is the whole image"
        );
    }

    #[test]
    fn source_rectangle_crops_in_pixels_and_one_axis_keeps_the_aspect_ratio() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        let payload = general_purpose::STANDARD.encode([7u8; 8 * 4 * 4]);
        // 8x4 RGBA cropped to its right half, displayed four cells wide.
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=32,s=8,v=4,x=4,w=4,h=4,c=4,i=1;{payload}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        let image = &visible[0];
        assert_eq!(
            (image.source_x, image.source_y, image.source_width, image.source_height),
            (4, 0, 4, 4)
        );
        // 4 cells wide at 10px per cell scales the 4x4 crop to 40x40px, which
        // is two 20px rows.
        assert_eq!((image.cols, image.rows), (4, 2));
        assert_eq!(image.fit, TerminalImageFit::Scale);

        // Only rows: the width follows from the crop's aspect ratio.
        let mut tall = KittyGraphics::new();
        feed(
            &mut tall,
            format!("\x1b_Ga=T,f=32,s=8,v=4,r=2,i=2;{payload}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = tall.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        // 2 rows (40px) for a 4px-high source is a 10x scale: 8px wide becomes
        // 80px, which is eight 10px columns.
        assert_eq!((visible[0].cols, visible[0].rows), (8, 2));

        // No cell size at all keeps the native pixel mapping.
        let mut native = KittyGraphics::new();
        feed(
            &mut native,
            format!("\x1b_Ga=T,f=32,s=8,v=4,w=4,h=4,i=3;{payload}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = native.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        assert_eq!((visible[0].cols, visible[0].rows), (1, 1));
        assert_eq!(visible[0].fit, TerminalImageFit::Pixel);
    }

    #[test]
    fn cell_offsets_use_upper_case_keys() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=100,X=3,Y=5,c=2,r=1,i=1;{PNG}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        assert_eq!((visible[0].offset_x, visible[0].offset_y), (3, 5));
    }

    #[test]
    fn put_reuses_a_transmitted_image_and_delete_removes_it() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        feed(
            &mut kitty,
            format!("\x1b_Ga=t,f=100,i=3;{PNG}\x1b\\").as_bytes(),
            &ctx,
        );
        assert!(kitty.viewport(10, 6, 0, false).is_empty(), "a=t does not place");

        let mut moved = context();
        moved.cursor_line = 6;
        moved.cursor_col = 0;
        feed(&mut kitty, b"\x1b_Ga=p,i=3,p=1\x1b\\", &moved);
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), 1);
        assert_eq!((visible[0].row, visible[0].col), (2, 0));

        feed(&mut kitty, b"\x1b_Ga=d,d=p,i=3,p=1\x1b\\", &moved);
        assert!(kitty.viewport(10, 6, 0, false).is_empty());

        feed(&mut kitty, b"\x1b_Ga=p,i=3\x1b\\", &moved);
        assert_eq!(kitty.viewport(10, 6, 0, false).len(), 1);
        feed(&mut kitty, b"\x1b_Ga=d,d=i,i=3\x1b\\", &moved);
        assert!(kitty.viewport(10, 6, 0, false).is_empty());
    }

    #[test]
    fn placements_paint_bottom_to_top_and_leave_the_inactive_screen() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=100,i=1,z=5;{PNG}\x1b\\").as_bytes(),
            &ctx,
        );
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=100,i=2,z=-1;{PNG}\x1b\\").as_bytes(),
            &ctx,
        );
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(
            visible.iter().map(|image| image.z_index).collect::<Vec<_>>(),
            vec![-1, 5]
        );
        // The alternate screen has its own placements; primary ones are hidden.
        assert!(kitty.viewport(10, 6, 0, true).is_empty());
    }

    #[test]
    fn oversized_command_drops_the_pending_transfer() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        feed(
            &mut kitty,
            format!("\x1b_Ga=T,f=100,i=1,m=1;{}\x1b\\", "A".repeat(64)).as_bytes(),
            &ctx,
        );
        // A command past the capture cap must not resurrect the transfer.
        kitty.begin_capture();
        let oversized = vec![b'A'; CAPTURE_MAX + 8];
        let mut data = b"\x1b_Gm=0;".to_vec();
        data.extend_from_slice(&oversized);
        data.extend_from_slice(b"\x1b\\");
        let end = kitty.continue_capture(&data, 3, &ctx);
        assert_eq!(end, data.len());
        assert!(kitty.viewport(10, 6, 0, false).is_empty());
    }

    #[test]
    fn budget_evicts_the_oldest_image_with_its_placements() {
        let mut kitty = KittyGraphics::new();
        let ctx = context();
        for id in 1..=(MAX_IMAGES as u32 + 2) {
            feed(
                &mut kitty,
                format!("\x1b_Ga=T,f=100,i={id};{PNG}\x1b\\").as_bytes(),
                &ctx,
            );
        }
        let visible = kitty.viewport(10, 6, 0, false);
        assert_eq!(visible.len(), MAX_IMAGES);
        // The oldest ids were evicted, so the retained set is the newest run.
        let ids: Vec<u64> = visible.iter().map(|image| image.id).collect();
        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
