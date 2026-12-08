use super::*;
use std::{cell::RefCell, rc::Rc};

unsafe extern "C" fn wrong_version() -> *const c_char {
    c"1.0.3".as_ptr()
}

unsafe extern "C" fn correct_version() -> *const c_char {
    c"1.0.2".as_ptr()
}

unsafe extern "C" fn wrong_build_info(_: c_int, out: *mut c_void) -> c_int {
    unsafe { out.cast::<usize>().write(9) };
    0
}

#[test]
fn rejects_wrong_version_and_build_info() {
    assert_eq!(
        validate_version(wrong_version, wrong_build_info),
        Err(FfiError::VersionMismatch)
    );
    assert_eq!(
        validate_version(correct_version, wrong_build_info),
        Err(FfiError::VersionMismatch)
    );
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
fn missing_native_library_is_unavailable() {
    let path = std::env::current_exe()
        .unwrap()
        .with_file_name("missing-ghostty-vt");
    assert!(matches!(
        Api::load_at(&path),
        Err(FfiError::LibraryUnavailable)
    ));
    assert_eq!(
        fallback_reason(Err(FfiError::LibraryUnavailable)),
        "ghostty-init-failed: native library unavailable"
    );
    assert_eq!(
        fallback_reason(Err(FfiError::VersionMismatch)),
        "ghostty-init-failed: ABI version mismatch"
    );
    assert_eq!(fallback_reason(Ok(())), "backend-unavailable");
    let invalid_image = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert!(matches!(
        Api::load_at(&invalid_image),
        Err(FfiError::LibraryUnavailable)
    ));
}

#[test]
fn callback_copies_borrowed_bytes_and_contains_panic() {
    let received = Rc::new(RefCell::new(Vec::new()));
    let captured = received.clone();
    let mut state = CallbackState::new(move |bytes| {
        captured.borrow_mut().push(bytes);
        panic!("callback panic");
    });
    let mut source = b"reply".to_vec();
    unsafe {
        write_pty_callback(
            std::ptr::null_mut(),
            (&mut state as *mut CallbackState).cast(),
            source.as_ptr(),
            source.len(),
        );
    }
    source.fill(0);
    assert_eq!(&*received.borrow(), &[b"reply".to_vec()]);
    assert!(state.panicked);
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
#[test]
#[ignore = "requires a pinned native library; see phase2-ffi-layer.md"]
fn pinned_native_lifecycle_and_callback() {
    use std::sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    };

    static NATIVE_FREE: OnceLock<FreeFn> = OnceLock::new();
    static FREE_COUNT: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn counting_free(handle: Handle) {
        unsafe { NATIVE_FREE.get().unwrap()(handle) };
        FREE_COUNT.fetch_add(1, Ordering::Relaxed);
    }
    unsafe extern "C" fn reject_set(_: Handle, _: c_int, _: *const c_void) -> c_int {
        -1
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    let mut api = {
        let path =
            std::env::var_os("CODUX_T21_TEST_DLL").expect("absolute path to pinned native library");
        Api::load_at(std::path::Path::new(&path)).expect("pinned native ABI")
    };
    #[cfg(target_os = "macos")]
    let mut api = Api::load().expect("pinned XCFramework ABI");
    assert!(matches!(
        api._library.symbol(c"codux_nonexistent_ghostty_symbol"),
        Err(FfiError::SymbolUnavailable)
    ));
    assert!(NATIVE_FREE.set(api.free).is_ok());
    api.free = counting_free;
    let replies = Rc::new(RefCell::new(Vec::new()));
    let captured = replies.clone();
    {
        let mut terminal = api
            .terminal(20, 4, move |bytes| captured.borrow_mut().extend(bytes))
            .unwrap();
        terminal.write(b"hi\x1b[6n").unwrap();
    }
    assert_eq!(&*replies.borrow(), b"\x1b[1;3R");
    assert_eq!(Rc::strong_count(&replies), 1);
    assert_eq!(FREE_COUNT.load(Ordering::Relaxed), 1);
    let mut terminal = api
        .terminal(20, 4, |_| panic!("native callback panic"))
        .unwrap();
    assert_eq!(terminal.write(b"\x1b[6n"), Err(FfiError::CallbackPanicked));
    drop(terminal);
    assert_eq!(FREE_COUNT.load(Ordering::Relaxed), 2);
    api.set = reject_set;
    let captured = replies.clone();
    assert!(matches!(
        api.terminal(20, 4, move |bytes| captured.borrow_mut().extend(bytes)),
        Err(FfiError::InitializationFailed)
    ));
    assert_eq!(FREE_COUNT.load(Ordering::Relaxed), 3);
    assert_eq!(Rc::strong_count(&replies), 1);
}

#[cfg(target_os = "windows")]
#[test]
#[ignore = "requires an isolated exe directory with or without the pinned DLL"]
fn deployed_windows_facade_fallback() {
    use crate::{HeadlessTerminalScreen, VtBackendKind};
    let expected = std::env::var("CODUX_T21_EXPECT_REASON").expect("expected deployment reason");
    let preference = serde_json::from_str::<VtBackendKind>(r#""ghostty""#).unwrap();
    let mut screen = HeadlessTerminalScreen::new_with_backend(preference, 20, 4, 20, None);
    assert_eq!(screen.backend_kind(), VtBackendKind::Alacritty);
    assert_eq!(
        screen.backend_fallback_reason().as_deref(),
        Some(expected.as_str())
    );
    screen.process(b"hello");
    let mut alacritty = HeadlessTerminalScreen::new(20, 4, 20);
    alacritty.process(b"hello");
    assert_eq!(screen.snapshot(), alacritty.snapshot());
    assert_eq!(serde_json::to_string(&preference).unwrap(), r#""ghostty""#);
}

#[cfg(target_os = "windows")]
#[test]
fn ghostty_core_deployed_windows_facade() {
    use crate::{HeadlessTerminalScreen, VtBackendKind};
    let present = std::env::var("CODUX_T22_EXPECT_DEPLOYED").as_deref() == Ok("1");
    let preference = serde_json::from_str::<VtBackendKind>(r#""ghostty""#).unwrap();
    let mut screen = HeadlessTerminalScreen::new_with_backend(preference, 20, 4, 20, None);
    if present {
        assert_eq!(preference.unavailable_reason(), None);
        assert_eq!(screen.backend_kind(), VtBackendKind::Ghostty);
        assert_eq!(screen.backend_fallback_reason(), None);
    } else {
        assert_eq!(screen.backend_kind(), VtBackendKind::Alacritty);
        assert_eq!(
            screen.backend_fallback_reason().as_deref(),
            Some("ghostty-init-failed: native library unavailable")
        );
    }
    let mut stable = HeadlessTerminalScreen::new(20, 4, 20);
    for target in [&mut screen, &mut stable] {
        target.process_replay(b"old\r\n");
        target.process(b"hello\x1b[31mworld");
    }
    assert_eq!(screen.snapshot(), stable.snapshot());
    assert_eq!(serde_json::to_string(&preference).unwrap(), r#""ghostty""#);
}
