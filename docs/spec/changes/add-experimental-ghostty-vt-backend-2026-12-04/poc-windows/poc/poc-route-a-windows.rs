// T0.3 route A PoC: official libghostty-vt 1.0.2 C ABI + minimal Rust thin FFI,
// built for x86_64-pc-windows-msvc and linked through ghostty-vt.lib (the DLL
// import library). Normal function only: printable text, documented queries,
// resize, free, and normal process startup/shutdown.
use std::ffi::{c_char, c_int, c_void, CStr};
use std::thread;

type Terminal = *mut c_void;
type Formatter = *mut c_void;

const OPT_USERDATA: c_int = 1;
const OPT_WRITE_PTY: c_int = 2;
const DATA_COLS: c_int = 1;
const DATA_ROWS: c_int = 2;
const DATA_CURSOR_X: c_int = 3;
const DATA_CURSOR_Y: c_int = 4;
const BUILD_INFO_SIMD: c_int = 1;

#[repr(C)]
struct Capture {
    data: Vec<u8>,
}

extern "C" {
    fn ghostty_version() -> *const c_char;
    fn ghostty_build_info(data: c_int, out: *mut c_void) -> c_int;
    fn ghostty_terminal_new(
        allocator: *const c_void,
        terminal: *mut Terminal,
        cols: u16,
        rows: u16,
    ) -> c_int;
    fn ghostty_terminal_free(terminal: Terminal);
    fn ghostty_terminal_set(terminal: Terminal, option: c_int, value: *const c_void) -> c_int;
    fn ghostty_terminal_get(terminal: Terminal, data: c_int, out: *mut c_void) -> c_int;
    fn ghostty_terminal_vt_write(terminal: Terminal, data: *const u8, len: usize);
    fn ghostty_terminal_resize(
        terminal: Terminal,
        cols: u16,
        rows: u16,
        cell_width_px: u32,
        cell_height_px: u32,
    ) -> c_int;
    fn ghostty_formatter_terminal_new(
        allocator: *const c_void,
        formatter: *mut Formatter,
        terminal: Terminal,
    ) -> c_int;
    fn ghostty_formatter_format_buf(
        formatter: Formatter,
        buf: *mut u8,
        buf_len: usize,
        out_written: *mut usize,
    ) -> c_int;
    fn ghostty_formatter_free(formatter: Formatter);
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> *mut c_void;
    fn GetModuleFileNameW(hModule: *mut c_void, lpFilename: *mut u16, nSize: u32) -> u32;
}

fn loaded_dll_path() -> String {
    let name: Vec<u16> = "ghostty-vt.dll\0".encode_utf16().collect();
    let mut buf = vec![0u16; 1024];
    unsafe {
        let handle = GetModuleHandleW(name.as_ptr());
        if handle.is_null() {
            return "<not loaded>".to_string();
        }
        let len = GetModuleFileNameW(handle, buf.as_mut_ptr(), buf.len() as u32);
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

unsafe extern "C" fn on_write_pty(
    _terminal: Terminal,
    userdata: *mut c_void,
    data: *const u8,
    len: usize,
) {
    // The callback borrows `data` only for the call; copy it (contract).
    let capture = &mut *(userdata as *mut Capture);
    capture
        .data
        .extend_from_slice(std::slice::from_raw_parts(data, len));
}

fn escape(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        match b {
            0x1b => out.push_str("\\e"),
            b'\r' => out.push_str("\\r"),
            b'\n' => out.push_str("\\n"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\x{:02x}", b)),
        }
    }
    out
}

fn worker() {
    println!("worker_thread={:?}", thread::current().id());

    unsafe {
        let version = CStr::from_ptr(ghostty_version())
            .to_string_lossy()
            .into_owned();
        println!("library_version={}", version);
        assert_eq!(version, "1.0.2", "library/header version mismatch");

        let mut simd = false;
        let r = ghostty_build_info(BUILD_INFO_SIMD, &mut simd as *mut bool as *mut c_void);
        println!("build_info_simd_result={} simd={}", r, simd);

        let mut terminal: Terminal = std::ptr::null_mut();
        let r = ghostty_terminal_new(std::ptr::null(), &mut terminal, 80, 24);
        println!(
            "terminal_new_result={} nonnull={}",
            r,
            !terminal.is_null()
        );
        assert_eq!(r, 0);

        let capture = Box::into_raw(Box::new(Capture { data: Vec::new() }));
        let r = ghostty_terminal_set(terminal, OPT_USERDATA, capture as *const c_void);
        println!("set_userdata_result={}", r);
        let r = ghostty_terminal_set(terminal, OPT_WRITE_PTY, on_write_pty as *const c_void);
        println!("set_write_pty_result={}", r);

        // 1. Feed printable text with a color sequence.
        let text = b"Hello, \x1b[1;32mworld\x1b[0m!\r\nSecond line\r\n";
        ghostty_terminal_vt_write(terminal, text.as_ptr(), text.len());
        println!("fed_text_bytes={}", text.len());

        // 2. Normal documented queries: DA1 and CPR.
        ghostty_terminal_vt_write(terminal, b"\x1b[c".as_ptr(), 3);
        ghostty_terminal_vt_write(terminal, b"\x1b[6n".as_ptr(), 4);
        let replies = (*capture).data.clone();
        println!("write_pty_len={}", replies.len());
        println!("write_pty_escaped={}", escape(&replies));
        println!("write_pty_has_da1={}", escape(&replies).contains("?62;22c"));
        println!("write_pty_has_cpr={}", escape(&replies).contains('R'));
        (*capture).data.clear();

        // 3. Snapshot readback through the formatter (plain text).
        let mut formatter: Formatter = std::ptr::null_mut();
        let r = ghostty_formatter_terminal_new(std::ptr::null(), &mut formatter, terminal);
        println!("formatter_new_result={}", r);
        assert_eq!(r, 0);

        let mut needed = 0usize;
        let mut r = ghostty_formatter_format_buf(
            formatter,
            std::ptr::null_mut(),
            0,
            &mut needed,
        );
        println!("format_size_result={} needed={}", r, needed);
        let mut buf = vec![0u8; needed];
        let mut written = 0usize;
        r = ghostty_formatter_format_buf(formatter, buf.as_mut_ptr(), buf.len(), &mut written);
        let screen = String::from_utf8_lossy(&buf[..written]).into_owned();
        println!("format_result={} written={}", r, written);
        println!("screen_begin");
        print!("{}", screen);
        println!("screen_end");
        println!("screen_has_hello={}", screen.contains("Hello, world!"));
        println!("screen_has_second={}", screen.contains("Second line"));
        ghostty_formatter_free(formatter);

        // 4. Resize and read back dimensions.
        let r = ghostty_terminal_resize(terminal, 100, 30, 8, 16);
        println!("resize_result={}", r);
        let mut cols: u16 = 0;
        let mut rows: u16 = 0;
        let rc = ghostty_terminal_get(terminal, DATA_COLS, &mut cols as *mut u16 as *mut c_void);
        let rr = ghostty_terminal_get(terminal, DATA_ROWS, &mut rows as *mut u16 as *mut c_void);
        println!(
            "after_resize_get_results=({},{}) cols={} rows={}",
            rc, rr, cols, rows
        );
        assert_eq!((cols, rows), (100, 30));

        // 5. Feed after resize and read the cursor.
        ghostty_terminal_vt_write(terminal, b"After resize\r\n".as_ptr(), 13);
        let mut cx: u16 = 0;
        let mut cy: u16 = 0;
        ghostty_terminal_get(terminal, DATA_CURSOR_X, &mut cx as *mut u16 as *mut c_void);
        ghostty_terminal_get(terminal, DATA_CURSOR_Y, &mut cy as *mut u16 as *mut c_void);
        println!("cursor_after_feed=({},{})", cx, cy);

        // 6. Free on the same thread that created the handle.
        ghostty_terminal_free(terminal);
        println!("terminal_freed_on_thread={:?}", thread::current().id());
        drop(Box::from_raw(capture));
    }
    println!("ROUTE_A_POC_OK");
}

fn main() {
    println!("arch={}", std::env::consts::ARCH);
    println!("pointer_width={}", std::mem::size_of::<usize>() * 8);
    let exe = std::env::current_exe().expect("current exe");
    let exe_dir = exe.parent().expect("exe dir");
    println!("exe_dir={}", exe_dir.display());
    let dll = exe_dir.join("ghostty-vt.dll");
    println!("dll_beside_exe={}", dll.is_file());
    assert!(dll.is_file(), "ghostty-vt.dll must be deployed next to the exe");
    println!("loaded_dll_path={}", loaded_dll_path());

    let handle = thread::Builder::new()
        .name("vt-worker".into())
        .spawn(worker)
        .expect("spawn worker");
    handle.join().expect("worker panicked");
    std::process::exit(0);
}
