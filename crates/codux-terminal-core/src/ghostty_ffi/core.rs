// Pinned 1.0.2 ABI: terminal.h, grid_ref.h, grid_ref_tracked.h, point.h, screen.h, style.h, render.h.
use super::*;

#[repr(C)]
#[derive(Default)]
struct GridRef {
    node: *mut c_void,
    x: u16,
    y: u16,
}

#[repr(C)]
struct Point {
    tag: c_int,
    // GhosttyPointValue is a 16-byte, 8-aligned union.
    value: [u64; 2],
}

#[repr(C)]
#[derive(Default)]
struct PointCoordinate {
    x: u16,
    y: u32,
}

#[repr(C)]
struct Scroll {
    tag: c_int,
    value: [u64; 2],
}

#[repr(C)]
#[derive(Default)]
struct Mode {
    mode: u16,
    value: bool,
}

#[repr(C)]
#[derive(Default)]
struct Scrollbar {
    total: u64,
    offset: u64,
    len: u64,
}

#[repr(C)]
#[derive(Default)]
struct NativeString {
    ptr: *const u8,
    len: usize,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct NativeStyle {
    pub fg: [u8; 4],
    pub bg: [u8; 4],
    pub underline: [u8; 4],
    pub flags: u16,
    reserved: u16,
}

const _: () = {
    assert!(size_of::<Point>() == 24);
    assert!(size_of::<PointCoordinate>() == 8);
    assert!(std::mem::offset_of!(PointCoordinate, y) == 4);
    assert!(size_of::<Scroll>() == 24);
    assert!(size_of::<NativeStyle>() == 16);
    assert!(size_of::<Mode>() == 4);
};

macro_rules! core_api {
    ($( $field:ident: $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?; )*) => {
        #[derive(Clone)]
        pub(super) struct CoreApi {
            $( $field: unsafe extern "C" fn($($ty),*) $(-> $ret)?, )*
        }
        impl CoreApi {
            pub(super) fn load(lib: &native::Library) -> Result<Self, FfiError> {
                Ok(Self {
                    $( $field: unsafe { std::mem::transmute::<*const c_void,
                        unsafe extern "C" fn($($ty),*) $(-> $ret)?>(
                        lib.symbol(CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()).unwrap())?
                    ) }, )*
                })
            }
        }
        #[cfg(all(target_os = "macos", ghostty_vt_static))]
        pub(super) fn static_symbol(name: &CStr) -> Result<*const c_void, FfiError> {
            unsafe extern "C" { $( fn $name($($arg: $ty),*) $(-> $ret)?; )* }
            $( if name.to_bytes() == stringify!($name).as_bytes() {
                return Ok($name as *const c_void);
            } )*
            Err(FfiError::SymbolUnavailable)
        }
    }
}

core_api! {
    get: ghostty_terminal_get(terminal: Handle, key: c_int, out: *mut c_void) -> c_int;
    resize: ghostty_terminal_resize(terminal: Handle, cols: u16, rows: u16, width: u32, height: u32) -> c_int;
    scroll: ghostty_terminal_scroll_viewport(terminal: Handle, behavior: Scroll) -> c_int;
    grid: ghostty_terminal_grid_ref(terminal: Handle, point: Point, out: *mut GridRef) -> c_int;
    track: ghostty_terminal_grid_ref_track(terminal: Handle, point: Point, out: *mut Handle) -> c_int;
    track_set: ghostty_tracked_grid_ref_set(reference: Handle, terminal: Handle, point: Point) -> c_int;
    track_point: ghostty_tracked_grid_ref_point(reference: Handle, tag: c_int, out: *mut PointCoordinate) -> c_int;
    track_free: ghostty_tracked_grid_ref_free(reference: Handle);
    cell: ghostty_grid_ref_cell(reference: *const GridRef, out: *mut u64) -> c_int;
    row: ghostty_grid_ref_row(reference: *const GridRef, out: *mut u64) -> c_int;
    style: ghostty_grid_ref_style(reference: *const GridRef, out: *mut NativeStyle) -> c_int;
    graphemes: ghostty_grid_ref_graphemes(reference: *const GridRef, out: *mut u32, cap: usize, len: *mut usize) -> c_int;
    link: ghostty_grid_ref_hyperlink_uri(reference: *const GridRef, out: *mut u8, cap: usize, len: *mut usize) -> c_int;
    cell_get: ghostty_cell_get(cell: u64, key: c_int, out: *mut c_void) -> c_int;
    row_get: ghostty_row_get(row: u64, key: c_int, out: *mut c_void) -> c_int;
    render_new: ghostty_render_state_new(allocator: *const c_void, out: *mut Handle) -> c_int;
    render_free: ghostty_render_state_free(render: Handle);
    render_update: ghostty_render_state_update(render: Handle, terminal: Handle) -> c_int;
    render_get: ghostty_render_state_get(render: Handle, key: c_int, out: *mut c_void) -> c_int;
}

fn check(result: c_int) -> Result<(), FfiError> {
    if result == 0 {
        Ok(())
    } else {
        Err(FfiError::OperationFailed)
    }
}

pub(crate) struct NativeCell {
    pub text: String,
    pub wide: i32,
    pub style: NativeStyle,
    pub link: Option<String>,
}

pub(crate) struct CoreTerminal {
    terminal: Terminal,
    render: NonNull<c_void>,
    history_origin: Option<NonNull<c_void>>,
    scrollback_lines: usize,
}

impl CoreTerminal {
    pub(crate) fn new(
        cols: u16,
        rows: u16,
        scrollback: usize,
        path: Option<&std::path::Path>,
    ) -> Result<Self, FfiError> {
        #[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
        let api = match path {
            Some(path) => Api::load_at(path)?,
            None => Api::load()?,
        };
        #[cfg(not(all(test, any(target_os = "windows", target_os = "linux"))))]
        let api = {
            let _ = path;
            Api::load()?
        };
        let mut terminal = api.terminal(cols, rows, |_| {})?;
        terminal.enable_effects()?;
        let mut render = ptr::null_mut();
        check(unsafe { (api.core.render_new)(ptr::null(), &mut render) })?;
        let mut result = Self {
            terminal,
            render: NonNull::new(render).ok_or(FfiError::InitializationFailed)?,
            history_origin: None,
            scrollback_lines: scrollback,
        };
        result.set_scrollback(scrollback)?;
        #[cfg(target_os = "windows")]
        result.set(41, &false)?;
        result.resize(cols, rows, 10, 20)?;
        Ok(result)
    }

    fn api(&self) -> &CoreApi {
        &self.terminal.api.core
    }
    fn raw(&self) -> Handle {
        self.terminal.raw.as_ptr()
    }

    // Each key is paired with its pinned header output type at the call site.
    unsafe fn get<T: Default>(&self, key: c_int) -> Result<T, FfiError> {
        let mut value = T::default();
        check(unsafe { (self.api().get)(self.raw(), key, (&mut value as *mut T).cast()) })?;
        Ok(value)
    }

    fn set<T>(&mut self, key: c_int, value: &T) -> Result<(), FfiError> {
        check(unsafe { (self.terminal.api.set)(self.raw(), key, (value as *const T).cast()) })
    }

    pub(crate) fn write(&mut self, bytes: &[u8]) -> Result<(), FfiError> {
        self.terminal.write(bytes)?;
        if unsafe { self.get::<bool>(33)? } {
            return Err(FfiError::OperationFailed);
        }
        Ok(())
    }
    pub(crate) fn drain_effects(&mut self) -> Vec<NativeEffect> {
        self.terminal.drain_effects()
    }
    pub(crate) fn resize(
        &mut self,
        cols: u16,
        rows: u16,
        width: u32,
        height: u32,
    ) -> Result<(), FfiError> {
        check(unsafe { (self.api().resize)(self.raw(), cols, rows, width, height) })?;
        if !self.scrollback_limits_match(self.scrollback_lines)? {
            self.set_scrollback(self.scrollback_lines)?;
        }
        Ok(())
    }

    fn scrollback_limits_match(&self, lines: usize) -> Result<bool, FfiError> {
        let mut bytes = 0usize;
        let status = unsafe { (self.api().get)(self.raw(), 34, (&mut bytes as *mut usize).cast()) };
        // NO_VALUE is the documented representation of an unlimited byte cap.
        let bytes_match = match status {
            0 => lines == 0 && bytes == 0,
            -4 => lines != 0,
            other => {
                check(other)?;
                false
            }
        };
        let mut configured = 0usize;
        let status = unsafe { (self.api().get)(self.raw(), 35, (&mut configured as *mut usize).cast()) };
        let lines_match = match status {
            0 => configured == lines,
            -4 => lines == usize::MAX,
            other => {
                check(other)?;
                false
            }
        };
        Ok(bytes_match && lines_match)
    }

    pub(crate) fn set_scrollback(&mut self, lines: usize) -> Result<(), FfiError> {
        self.set(29, &lines)?;
        // The native default byte budget would truncate ordinary line budgets
        // early. Zero disables history; otherwise the configured line cap governs.
        self.set(28, &if lines == 0 { 0usize } else { usize::MAX })?;
        if !self.scrollback_limits_match(lines)? {
            return Err(FfiError::OperationFailed);
        }
        self.scrollback_lines = lines;
        Ok(())
    }

    #[cfg(test)]
    fn configured_scrollback(&self) -> Result<usize, FfiError> {
        unsafe { self.get(35) }
    }
    #[cfg(test)]
    fn pixel_size(&self) -> Result<(u32, u32), FfiError> {
        unsafe { Ok((self.get(16)?, self.get(17)?)) }
    }
    pub(crate) fn size(&self) -> Result<(usize, usize), FfiError> {
        Ok((
            unsafe { self.get::<u16>(1)? } as usize,
            unsafe { self.get::<u16>(2)? } as usize,
        ))
    }
    pub(crate) fn cursor(&self) -> Result<(usize, usize, bool), FfiError> {
        unsafe {
            Ok((
                self.get::<u16>(4)? as usize,
                self.get::<u16>(3)? as usize,
                self.get(7)?,
            ))
        }
    }
    pub(crate) fn cursor_shape(&mut self) -> Result<i32, FfiError> {
        let mut shape = 0i32;
        check(unsafe { (self.api().render_update)(self.render.as_ptr(), self.raw()) })?;
        check(unsafe {
            (self.api().render_get)(self.render.as_ptr(), 10, (&mut shape as *mut i32).cast())
        })?;
        Ok(shape)
    }
    pub(crate) fn alternate(&self) -> Result<bool, FfiError> {
        Ok(unsafe { self.get::<c_int>(6)? } == 1)
    }
    pub(crate) fn kitty_flags(&self) -> Result<u8, FfiError> {
        unsafe { self.get(8) }
    }
    pub(crate) fn mode(&self, number: u16) -> Result<bool, FfiError> {
        let mut mode = Mode {
            mode: number,
            value: false,
        };
        check(unsafe { (self.api().get)(self.raw(), 37, (&mut mode as *mut Mode).cast()) })?;
        Ok(mode.value)
    }
    pub(crate) fn title(&self) -> Result<Option<String>, FfiError> {
        let title: NativeString = unsafe { self.get(12)? };
        if title.len == 0 {
            return Ok(None);
        }
        if title.ptr.is_null() || title.len > isize::MAX as usize {
            return Err(FfiError::OperationFailed);
        }
        Ok(Some(
            String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(title.ptr, title.len) })
                .into_owned(),
        ))
    }
    pub(crate) fn scrollback(&self) -> Result<usize, FfiError> {
        unsafe { self.get(15) }
    }
    /// Oldest exposed primary row, tracked across native page eviction and reflow.
    pub(crate) fn history_origin(&self) -> Result<usize, FfiError> {
        let Some(reference) = self.history_origin else {
            return Ok(0);
        };
        let mut point = PointCoordinate::default();
        let result = unsafe { (self.api().track_point)(reference.as_ptr(), 2, &mut point) };
        if result == -4 {
            return Ok(0);
        }
        check(result)?;
        Ok(point.y as usize)
    }

    pub(crate) fn set_history_origin(&mut self, row: usize) -> Result<(), FfiError> {
        let point = Point {
            tag: 2,
            value: [(row as u64) << 32, 0],
        };
        if let Some(reference) = self.history_origin {
            check(unsafe { (self.api().track_set)(reference.as_ptr(), self.raw(), point) })
        } else {
            let mut reference = ptr::null_mut();
            check(unsafe { (self.api().track)(self.raw(), point, &mut reference) })?;
            self.history_origin = Some(NonNull::new(reference).ok_or(FfiError::OperationFailed)?);
            Ok(())
        }
    }
    pub(crate) fn display_offset(&self) -> Result<usize, FfiError> {
        let bar: Scrollbar = unsafe { self.get(9)? };
        Ok(bar.total.saturating_sub(bar.len).saturating_sub(bar.offset) as usize)
    }
    pub(crate) fn scroll_to(&mut self, offset: usize) -> Result<(), FfiError> {
        let row = self.scrollback()?.saturating_sub(offset);
        check(unsafe {
            (self.api().scroll)(
                self.raw(),
                Scroll {
                    tag: if offset == 0 { 1 } else { 3 },
                    value: [row as u64, 0],
                },
            )
        })
    }
    fn grid(&self, tag: c_int, row: usize, col: usize) -> Result<GridRef, FfiError> {
        let mut reference = GridRef::default();
        // Coordinate x occupies the first 16 bits and y starts at byte 4.
        let coordinate = (col as u64) | ((row as u64) << 32);
        check(unsafe {
            (self.api().grid)(
                self.raw(),
                Point {
                    tag,
                    value: [coordinate, 0],
                },
                &mut reference,
            )
        })?;
        Ok(reference)
    }
    #[cfg(test)]
    pub(crate) fn external_image_media(&self) -> Result<(bool, bool, bool), FfiError> {
        // Pinned 1.0.2 GHOSTTY_TERMINAL_DATA_KITTY_IMAGE_MEDIUM_* keys.
        unsafe {
            Ok((self.get(27)?, self.get::<NativeString>(28)?.len != 0, self.get(29)?))
        }
    }

    #[cfg(test)]
    pub(crate) fn semantic_prompt_rows(&self) -> Result<Vec<usize>, FfiError> {
        let mut rows = Vec::new();
        for row in 0..self.scrollback()? + self.size()?.1 {
            let reference = self.grid(2, row, 0)?;
            let mut raw = 0u64;
            let mut value = 0i32;
            check(unsafe { (self.api().row)(&reference, &mut raw) })?;
            // GHOSTTY_ROW_DATA_SEMANTIC_PROMPT, primary prompt row = 1.
            check(unsafe { (self.api().row_get)(raw, 6, (&mut value as *mut i32).cast()) })?;
            if value == 1 {
                rows.push(row);
            }
        }
        Ok(rows)
    }

    pub(crate) fn wrapped(&self, row: usize) -> Result<bool, FfiError> {
        self.wrapped_at(1, row)
    }
    pub(crate) fn screen_wrapped(&self, row: usize) -> Result<bool, FfiError> {
        self.wrapped_at(2, row)
    }
    fn wrapped_at(&self, tag: c_int, row: usize) -> Result<bool, FfiError> {
        let reference = self.grid(tag, row, 0)?;
        let mut raw = 0u64;
        let mut value = false;
        check(unsafe { (self.api().row)(&reference, &mut raw) })?;
        check(unsafe { (self.api().row_get)(raw, 1, (&mut value as *mut bool).cast()) })?;
        Ok(value)
    }
    pub(crate) fn cell(&self, row: usize, col: usize) -> Result<NativeCell, FfiError> {
        self.cell_at(1, row, col)
    }
    pub(crate) fn screen_cell(&self, row: usize, col: usize) -> Result<NativeCell, FfiError> {
        self.cell_at(2, row, col)
    }
    fn cell_at(&self, tag: c_int, row: usize, col: usize) -> Result<NativeCell, FfiError> {
        let reference = self.grid(tag, row, col)?;
        let mut raw = 0u64;
        let mut wide = 0i32;
        let mut style = NativeStyle::default();
        check(unsafe { (self.api().cell)(&reference, &mut raw) })?;
        check(unsafe { (self.api().cell_get)(raw, 3, (&mut wide as *mut i32).cast()) })?;
        check(unsafe { (self.api().style)(&reference, &mut style) })?;
        let mut content = 0i32;
        check(unsafe { (self.api().cell_get)(raw, 2, (&mut content as *mut i32).cast()) })?;
        // Background-only erase cells store their color in the packed cell,
        // independently of the associated style.
        match content {
            2 => {
                let mut index = 0u8;
                check(unsafe { (self.api().cell_get)(raw, 10, (&mut index as *mut u8).cast()) })?;
                style.bg = [1, index, 0, 0];
            }
            3 => {
                let mut rgb = [0u8; 3];
                check(unsafe { (self.api().cell_get)(raw, 11, rgb.as_mut_ptr().cast()) })?;
                style.bg = [2, rgb[0], rgb[1], rgb[2]];
            }
            _ => {}
        }
        let graphemes = read_buffer(|buf, cap, len| unsafe {
            (self.api().graphemes)(&reference, buf, cap, len)
        })?;
        let text = graphemes
            .into_iter()
            .filter_map(char::from_u32)
            .filter(|c| !c.is_control())
            .collect();
        let uri =
            read_buffer(|buf, cap, len| unsafe { (self.api().link)(&reference, buf, cap, len) })?;
        let link = (!uri.is_empty()).then(|| String::from_utf8_lossy(&uri).into_owned());
        Ok(NativeCell {
            text,
            wide,
            style,
            link,
        })
    }
}

// Native buffers are copied before any terminal mutation invalidates a grid ref.
fn read_buffer<T: Copy + Default>(
    read: impl Fn(*mut T, usize, *mut usize) -> c_int,
) -> Result<Vec<T>, FfiError> {
    let mut len = 0;
    let mut stack = [T::default(); 8];
    match read(stack.as_mut_ptr(), stack.len(), &mut len) {
        0 if len <= stack.len() => Ok(stack[..len].to_vec()),
        -3 => {
            let mut buf = vec![T::default(); len];
            check(read(buf.as_mut_ptr(), buf.len(), &mut len))?;
            if len > buf.len() {
                return Err(FfiError::OperationFailed);
            }
            buf.truncate(len);
            Ok(buf)
        }
        _ => Err(FfiError::OperationFailed),
    }
}

impl Drop for CoreTerminal {
    fn drop(&mut self) {
        if let Some(reference) = self.history_origin {
            unsafe { (self.api().track_free)(reference.as_ptr()) };
        }
        unsafe { (self.api().render_free)(self.render.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghostty_corpus_a3_native_keycap_probe() {
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let mut terminal = CoreTerminal::new(40, 4, 500, path.as_deref()).unwrap();
        for (input, col) in [("1\u{fe0f}\u{20e3}", 0), ("\r\n❤\u{fe0f}", 0)] {
            terminal.write(input.as_bytes()).unwrap();
            let row = terminal.cursor().unwrap().0;
            let reference = terminal.grid(1, row, col).unwrap();
            let mut raw = [0u32; 8];
            let mut len = 0;
            let status = unsafe {
                (terminal.api().graphemes)(&reference, raw.as_mut_ptr(), raw.len(), &mut len)
            };
            assert_eq!(status, 0);
            let text = terminal.cell(row, col).unwrap().text;
            let codepoints: Vec<_> = text.chars().map(u32::from).collect();
            println!("A3 native input={input:?} status={status} raw={:x?} ffi={codepoints:x?}", &raw[..len]);
            assert_eq!(codepoints, raw[..len]);
            let expected: &[u32] = if input.starts_with('1') {
                &[0x31, 0x20e3]
            } else {
                &[0x2764, 0xfe0f]
            };
            assert_eq!(codepoints, expected);
        }
    }

    // Read the public grid ABI before the adapter projects spacer cells or the cursor.
    fn geometry_probe(terminal: &CoreTerminal, label: &str) {
        let (cols, rows) = terminal.size().unwrap();
        let history = terminal.scrollback().unwrap();
        let cursor = unsafe {
            (terminal.get::<u16>(4).unwrap(), terminal.get::<u16>(3).unwrap())
        };
        let ffi_cursor = terminal.cursor().unwrap();
        assert_eq!((cursor.0 as usize, cursor.1 as usize), (ffi_cursor.0, ffi_cursor.1));
        let mut grid = Vec::new();
        for row in 0..history + rows {
            let mut cells = Vec::new();
            for col in 0..cols {
                let reference = terminal.grid(2, row, col).unwrap();
                let mut raw = 0u64;
                let mut wide = 0i32;
                let mut codepoints = [0u32; 32];
                let mut len = 0;
                unsafe {
                    assert_eq!((terminal.api().cell)(&reference, &mut raw), 0);
                    assert_eq!((terminal.api().cell_get)(raw, 3, (&mut wide as *mut i32).cast()), 0);
                    assert_eq!((terminal.api().graphemes)(&reference, codepoints.as_mut_ptr(), codepoints.len(), &mut len), 0);
                }
                let ffi = terminal.screen_cell(row, col).unwrap();
                assert_eq!(ffi.wide, wide);
                assert_eq!(ffi.text.chars().map(u32::from).collect::<Vec<_>>(), codepoints[..len]);
                if len != 0 || wide != 0 {
                    cells.push((col, wide, codepoints[..len].to_vec()));
                }
            }
            let reference = terminal.grid(2, row, 0).unwrap();
            let mut raw = 0u64;
            let mut wrapped = false;
            unsafe {
                assert_eq!((terminal.api().row)(&reference, &mut raw), 0);
                assert_eq!((terminal.api().row_get)(raw, 1, (&mut wrapped as *mut bool).cast()), 0);
            }
            assert_eq!(terminal.screen_wrapped(row).unwrap(), wrapped);
            grid.push((row, wrapped, cells));
        }
        println!("A3 geometry native {label}: size={cols}x{rows} history={history} cursor={cursor:?} grid={grid:x?}");
    }

    #[test]
    fn ghostty_corpus_a3_native_geometry_probe() {
        use crate::HeadlessTerminalScreen;

        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let new = |cols, rows| CoreTerminal::new(cols, rows, 500, path.as_deref()).unwrap();
        let mut flags = new(40, 4);
        flags.write("L🇨🇳🇺🇸R".as_bytes()).unwrap();
        geometry_probe(&flags, "A3.2 flags");
        for (label, mode) in [("off", "\x1b[?2027l"), ("on", "\x1b[?2027h")] {
            let mut trial = new(40, 4);
            trial.write(mode.as_bytes()).unwrap();
            trial.write("L🇨🇳🇺🇸R".as_bytes()).unwrap();
            geometry_probe(&trial, label);
            let mut mixed = new(40, 4);
            mixed.write(mode.as_bytes()).unwrap();
            mixed.write("L👨‍👩‍👧‍👦R\r\nL👩🏽‍💻R\r\nL🇨R\r\nL👍🏽R".as_bytes()).unwrap();
            geometry_probe(&mixed, &format!("mixed {label}"));
        }
        let mut edits = new(40, 4);
        edits.write("L🇨🇳🇺🇸ABC".as_bytes()).unwrap();
        geometry_probe(&edits, "A3.4 before");
        for (label, bytes) in [
            ("ICH", "\x1b[1;10H\x1b[@X"),
            ("DCH", "\x1b[1;10H\x1b[P"),
            ("overwrite", "\x1b[1;10HZ"),
            ("fixed CUP", "\x1b[1;30H!"),
            ("source column", "\x1b[1;6H?"),
        ] {
            edits.write(bytes.as_bytes()).unwrap();
            geometry_probe(&edits, label);
        }
        let mut table = new(20, 5);
        table.write("┌──────┐\r\n│AB    │\r\n│🇨🇳    │\r\n│AB    │".as_bytes()).unwrap();
        geometry_probe(&table, "A3.5 sequential");
        table.write(" \x1b[5;1H│🇨🇳\x1b[5;8H│".as_bytes()).unwrap();
        geometry_probe(&table, "A3.5 fixed CUP");

        let mut reflow = new(12, 4);
        reflow.write("甲👨‍👩‍👧‍👦A🇨🇳B❤️C👍🏽D1E👩🏽‍💻F乙".repeat(3).as_bytes()).unwrap();
        geometry_probe(&reflow, "A3.6 initial 12");
        for cols in [24, 9, 12] {
            reflow.resize(cols, 4, 10, 20).unwrap();
            geometry_probe(&reflow, &format!("A3.6 resize {cols}"));
        }

        let mut source = HeadlessTerminalScreen::new(40, 4, 500);
        source.process("A🇨🇳B🇺🇸C".as_bytes());
        let keyframe = source.snapshot();
        let mut restored = new(40, 4);
        restored.write(keyframe.data.as_bytes()).unwrap();
        geometry_probe(&restored, "A3.8 source keyframe");
        restored.write(b"!").unwrap();
        geometry_probe(&restored, "A3.8 subsequent write");

        let input = "H0🇨🇳Z\r\nH1👩🏽‍💻Z\r\nH2❤️Z\r\nH3👍🏽Z\r\nH4中文1Z\r\n12345🇺🇸Q\r\nEND";
        let mut baseline = new(40, 4);
        baseline.write(input.as_bytes()).unwrap();
        geometry_probe(&baseline, "A3.11 live");
        let mut source = HeadlessTerminalScreen::new(40, 4, 500);
        source.process(input.as_bytes());
        let baseline = source.baseline_snapshot_request(200000, 2000, None).snapshot_with_integrity();
        let mut restored = new(40, 4);
        restored.write(baseline.history.unwrap().data.as_bytes()).unwrap();
        geometry_probe(&restored, "A3.11 source compact replay");
    }

    #[test]
    fn ghostty_responder_native_image_media_disabled() {
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let terminal = CoreTerminal::new(20, 4, 100, path.as_deref()).unwrap();
        assert!(!unsafe { terminal.get::<bool>(27) }.unwrap());
        assert_eq!(unsafe { terminal.get::<NativeString>(28) }.unwrap().len, 0);
        assert!(!unsafe { terminal.get::<bool>(29) }.unwrap());
    }
    #[test]
    fn ghostty_core_native_retention_limits() {
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let mut terminal = CoreTerminal::new(80, 4, 500, path.as_deref()).unwrap();
        for (label, resize) in [("new", None), ("resize 80x5", Some((80, 5))), ("resize 80x4", Some((80, 4)))] {
            if let Some((cols, rows)) = resize {
                terminal.resize(cols, rows, 10, 20).unwrap();
            }
            let mut bytes = 0usize;
            let status = unsafe { (terminal.api().get)(terminal.raw(), 34, (&mut bytes as *mut usize).cast()) };
            let lines = terminal.configured_scrollback().unwrap();
            println!("{label}: key34 status={status} value={bytes}, key35={lines}");
            assert_eq!(status, -4, "byte limit must be unlimited (NO_VALUE)");
            assert_eq!(lines, 500);
        }
        terminal.set(28, &10000usize).unwrap();
        terminal.resize(80, 4, 10, 20).unwrap();
        assert!(terminal.scrollback_limits_match(500).unwrap());
        // Measure the page boundary from read-only public GridRef fields.
        // Compare page identities only while the grid is unchanged.
        for row in 0..576 {
            terminal.write(format!("line-{row:04}\r\n").as_bytes()).unwrap();
        }
        let first = terminal.grid(2, 0, 0).unwrap();
        let page_rows = (1..terminal.scrollback().unwrap() + 4)
            .find(|&row| terminal.grid(2, row, 0).unwrap().node != first.node)
            .expect("a complete page boundary");
        println!("first page rows={page_rows}, history before eviction={}", terminal.scrollback().unwrap());
        for row in 576..600 {
            terminal.write(format!("line-{row:04}\r\n").as_bytes()).unwrap();
        }
        let retained = terminal.scrollback().unwrap();
        println!("native retained={retained}, page_rows={page_rows}");
        // Fixed 1.0.2, 80x4: sub-page cap evicts one complete page.
        assert_eq!(page_rows, 573);
        assert_eq!(retained, 597 - page_rows);
        assert_eq!(terminal.configured_scrollback().unwrap(), 500);
        assert!(terminal.scrollback_limits_match(500).unwrap());
    }

    #[test]
    fn ghostty_core_native_large_cap_page_retention() {
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let mut terminal = CoreTerminal::new(80, 4, 2000, path.as_deref()).unwrap();
        for row in 0..2600 {
            terminal.write(format!("line-{row:04}\r\n").as_bytes()).unwrap();
        }
        let first = terminal.grid(2, 0, 0).unwrap();
        let page_rows = (1..terminal.scrollback().unwrap() + 4)
            .find(|&row| terminal.grid(2, row, 0).unwrap().node != first.node)
            .expect("a complete retained page");
        let retained = terminal.scrollback().unwrap();
        println!("cap=2000: page_rows={page_rows}, retained={retained}");
        assert_eq!(terminal.configured_scrollback().unwrap(), 2000);
        assert!(terminal.scrollback_limits_match(2000).unwrap());
        assert!(page_rows < 2000, "fixture cap must exceed a native page");
        assert!(retained >= 2000 - page_rows + 1);
    }

    #[test]
    fn ghostty_core_native_config_and_dimensions() {
        let path = std::env::var_os("CODUX_T21_TEST_DLL").map(std::path::PathBuf::from);
        let mut terminal = CoreTerminal::new(20, 4, 100, path.as_deref()).unwrap();
        assert_eq!(terminal.configured_scrollback().unwrap(), 100);
        assert_eq!(terminal.pixel_size().unwrap(), (200, 80));
        terminal.set_scrollback(2).unwrap();
        assert_eq!(terminal.configured_scrollback().unwrap(), 2);
        terminal.resize(25, 5, 10, 20).unwrap();
        assert_eq!(terminal.pixel_size().unwrap(), (250, 100));
        #[cfg(target_os = "windows")]
        {
            terminal.set_scrollback(100).unwrap();
            terminal
                .write(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix")
                .unwrap();
            let before = terminal.scrollback().unwrap();
            assert!(before > 0);
            terminal.resize(25, 8, 10, 20).unwrap();
            assert_eq!(
                terminal.scrollback().unwrap(),
                before,
                "ConPTY must not pull history on growth"
            );
        }
    }
}
