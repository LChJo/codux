//! Minimal bindings to the pinned official libghostty-vt C ABI.
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    marker::PhantomData,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{self, NonNull},
    rc::Rc,
};

mod core;
mod native;
pub(crate) use core::{CoreTerminal, NativeCell};

const PIN_VERSION: &[u8] = env!("CODUX_GHOSTTY_VT_VERSION").as_bytes();
const PIN_COMPONENTS: [usize; 3] = [1, 0, 2];

type Handle = *mut c_void;
type VersionFn = unsafe extern "C" fn() -> *const c_char;
type BuildInfoFn = unsafe extern "C" fn(c_int, *mut c_void) -> c_int;
type NewFn = unsafe extern "C" fn(*const c_void, *mut Handle, u16, u16) -> c_int;
type FreeFn = unsafe extern "C" fn(Handle);
type SetFn = unsafe extern "C" fn(Handle, c_int, *const c_void) -> c_int;
type WriteFn = unsafe extern "C" fn(Handle, *const u8, usize);
type WritePtyFn = unsafe extern "C" fn(Handle, *mut c_void, *const u8, usize);

const _: () = {
    assert!(size_of::<c_int>() == 4);
    assert!(size_of::<u16>() == 2);
    assert!(size_of::<Handle>() == size_of::<usize>());
    assert!(size_of::<WritePtyFn>() == size_of::<Handle>());
};

const OPT_USERDATA: c_int = 1;
const OPT_WRITE_PTY: c_int = 2;
const OPT_BELL: c_int = 3;
const OPT_CLIPBOARD_WRITE: c_int = 27;

#[derive(Debug)]
pub(crate) enum NativeEffect {
    Write(Vec<u8>),
    Bell,
    ClipboardStore(String),
}

#[repr(C)]
struct BorrowedString {
    ptr: *const u8,
    len: usize,
}

impl BorrowedString {
    unsafe fn bytes(&self) -> Option<&[u8]> {
        if self.len == 0 {
            Some(&[])
        } else if self.ptr.is_null() || self.len > isize::MAX as usize {
            None
        } else {
            Some(unsafe { std::slice::from_raw_parts(self.ptr, self.len) })
        }
    }
}

#[repr(C)]
struct ClipboardContent {
    mime: BorrowedString,
    data: BorrowedString,
}

// Frozen GhosttyClipboardWrite layout in terminal.h (v1.0.2).
#[repr(C)]
struct ClipboardWrite {
    location: c_int,
    contents: *const ClipboardContent,
    contents_len: usize,
    name: BorrowedString,
    granted: bool,
    can_remember: bool,
    ctx: *const c_void,
    reply: unsafe extern "C" fn(*const ClipboardWrite, *const c_void),
}

const _: () = assert!(size_of::<ClipboardWrite>() == 8 * size_of::<usize>());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FfiError {
    LibraryUnavailable,
    SymbolUnavailable,
    VersionMismatch,
    InitializationFailed,
    CallbackPanicked,
    OperationFailed,
}

pub(crate) fn fallback_reason(result: Result<(), FfiError>) -> &'static str {
    match result {
        Ok(()) => "backend-unavailable",
        Err(FfiError::LibraryUnavailable) => "ghostty-init-failed: native library unavailable",
        Err(FfiError::SymbolUnavailable) => "ghostty-init-failed: native symbol unavailable",
        Err(FfiError::VersionMismatch) => "ghostty-init-failed: ABI version mismatch",
        Err(FfiError::InitializationFailed) => "ghostty-init-failed: native initialization failed",
        Err(FfiError::CallbackPanicked) => "ghostty-init-failed: native callback panicked",
        Err(FfiError::OperationFailed) => "ghostty-init-failed: native operation failed",
    }
}

fn validate_version(version: VersionFn, build_info: BuildInfoFn) -> Result<(), FfiError> {
    // Only the stable version-query signatures are used before validation.
    let version = unsafe { version() };
    if version.is_null() || unsafe { CStr::from_ptr(version) }.to_bytes() != PIN_VERSION {
        return Err(FfiError::VersionMismatch);
    }
    for (key, expected) in (6..=8).zip(PIN_COMPONENTS) {
        let mut actual = usize::MAX;
        if unsafe { build_info(key, (&mut actual as *mut usize).cast()) } != 0 || actual != expected
        {
            return Err(FfiError::VersionMismatch);
        }
    }
    Ok(())
}

#[derive(Clone)]
struct Api {
    new: NewFn,
    free: FreeFn,
    set: SetFn,
    write: WriteFn,
    // Function pointers remain valid until the final terminal is freed.
    core: core::CoreApi,
    _library: Rc<native::Library>,
    _thread_bound: PhantomData<Rc<()>>,
}

impl Api {
    fn load() -> Result<Self, FfiError> {
        Self::from_library(native::Library::open_default()?)
    }

    #[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
    fn load_at(path: &std::path::Path) -> Result<Self, FfiError> {
        Self::from_library(native::Library::open_at(path)?)
    }

    fn from_library(library: native::Library) -> Result<Self, FfiError> {
        // Each symbol has the exact signature from the pinned C headers.
        macro_rules! symbol {
            ($name:literal, $ty:ty) => {
                unsafe { std::mem::transmute::<*const c_void, $ty>(library.symbol($name)?) }
            };
        }
        validate_version(
            symbol!(c"ghostty_version", VersionFn),
            symbol!(c"ghostty_build_info", BuildInfoFn),
        )?;
        Ok(Self {
            new: symbol!(c"ghostty_terminal_new", NewFn),
            free: symbol!(c"ghostty_terminal_free", FreeFn),
            set: symbol!(c"ghostty_terminal_set", SetFn),
            write: symbol!(c"ghostty_terminal_vt_write", WriteFn),
            core: core::CoreApi::load(&library)?,
            _library: Rc::new(library),
            _thread_bound: PhantomData,
        })
    }

    fn terminal(
        &self,
        cols: u16,
        rows: u16,
        callback: impl FnMut(Vec<u8>) + 'static,
    ) -> Result<Terminal, FfiError> {
        if cols == 0 || rows == 0 {
            return Err(FfiError::InitializationFailed);
        }
        let mut raw = ptr::null_mut();
        if unsafe { (self.new)(ptr::null(), &mut raw, cols, rows) } != 0 {
            return Err(FfiError::InitializationFailed);
        }
        let raw = NonNull::new(raw).ok_or(FfiError::InitializationFailed)?;
        let state = NonNull::from(Box::leak(Box::new(CallbackState::new(callback))));
        let terminal = Terminal {
            api: self.clone(),
            raw,
            state,
        };
        if unsafe { (self.set)(raw.as_ptr(), OPT_USERDATA, state.as_ptr().cast()) } != 0
            || unsafe {
                (self.set)(
                    raw.as_ptr(),
                    OPT_WRITE_PTY,
                    write_pty_callback as WritePtyFn as *const c_void,
                )
            } != 0
        {
            return Err(FfiError::InitializationFailed);
        }
        Ok(terminal)
    }
}

struct CallbackState {
    callback: Box<dyn FnMut(Vec<u8>)>,
    panicked: bool,
    effects: Option<Vec<NativeEffect>>,
}

impl CallbackState {
    fn new(callback: impl FnMut(Vec<u8>) + 'static) -> Self {
        Self {
            callback: Box::new(callback),
            panicked: false,
            effects: None,
        }
    }
}

unsafe extern "C" fn write_pty_callback(
    _: Handle,
    userdata: *mut c_void,
    data: *const u8,
    len: usize,
) {
    if userdata.is_null() {
        return;
    }
    // The native terminal invokes callbacks synchronously on its owner thread.
    let state = unsafe { &mut *userdata.cast::<CallbackState>() };
    if state.panicked {
        return;
    }
    if len > isize::MAX as usize || (data.is_null() && len != 0) {
        state.panicked = true;
        return;
    }
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        let bytes = if len == 0 {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(data, len) }.to_vec()
        };
        if let Some(effects) = state.effects.as_mut() {
            effects.push(NativeEffect::Write(bytes));
        } else {
            (state.callback)(bytes);
        }
    })) {
        state.panicked = true;
        // A panic payload may itself panic during Drop; never unwind into C.
        std::mem::forget(payload);
    }
}

fn queue_effect(userdata: *mut c_void, effect: impl FnOnce() -> Option<NativeEffect>) {
    if userdata.is_null() {
        return;
    }
    let state = unsafe { &mut *userdata.cast::<CallbackState>() };
    if state.panicked {
        return;
    }
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        if let (Some(queue), Some(effect)) = (state.effects.as_mut(), effect()) {
            queue.push(effect);
        }
    })) {
        state.panicked = true;
        std::mem::forget(payload);
    }
}

unsafe extern "C" fn bell_callback(_: Handle, userdata: *mut c_void) {
    queue_effect(userdata, || Some(NativeEffect::Bell));
}

unsafe extern "C" fn clipboard_write_callback(
    _: Handle,
    userdata: *mut c_void,
    request: *const ClipboardWrite,
) {
    // Do not grant clipboard permission or access the system clipboard here.
    // Only an owned text event may reach the embedder after parsing returns.
    queue_effect(userdata, || {
        let request = unsafe { request.as_ref()? };
        if request.can_remember {
            return None;
        }
        if request.contents_len == 0 {
            return Some(NativeEffect::ClipboardStore(String::new()));
        }
        if request.contents_len != 1 || request.contents.is_null() {
            return None;
        }
        let content = unsafe { &*request.contents };
        if unsafe { content.mime.bytes()? } != b"text/plain" {
            return None;
        }
        let text = std::str::from_utf8(unsafe { content.data.bytes()? })
            .ok()?
            .to_owned();
        Some(NativeEffect::ClipboardStore(text))
    });
}
struct Terminal {
    api: Api,
    raw: NonNull<c_void>,
    state: NonNull<CallbackState>,
}

impl Terminal {
    fn enable_effects(&mut self) -> Result<(), FfiError> {
        unsafe { self.state.as_mut() }.effects = Some(Vec::new());
        for (key, callback) in [
            (OPT_BELL, bell_callback as *const c_void),
            (
                OPT_CLIPBOARD_WRITE,
                clipboard_write_callback as *const c_void,
            ),
        ] {
            if unsafe { (self.api.set)(self.raw.as_ptr(), key, callback) } != 0 {
                return Err(FfiError::InitializationFailed);
            }
        }
        Ok(())
    }

    fn drain_effects(&mut self) -> Vec<NativeEffect> {
        unsafe { self.state.as_mut() }
            .effects
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }
    fn write(&mut self, bytes: &[u8]) -> Result<(), FfiError> {
        if unsafe { self.state.as_ref() }.panicked {
            return Err(FfiError::CallbackPanicked);
        }
        unsafe { (self.api.write)(self.raw.as_ptr(), bytes.as_ptr(), bytes.len()) };
        if unsafe { self.state.as_ref() }.panicked {
            return Err(FfiError::CallbackPanicked);
        }
        Ok(())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // Userdata and library must outlive the native destructor.
        unsafe {
            (self.api.free)(self.raw.as_ptr());
            drop(Box::from_raw(self.state.as_ptr()));
        }
    }
}

pub(crate) fn unavailable_reason() -> Option<&'static str> {
    CoreTerminal::new(1, 1, 0, None)
        .err()
        .map(|err| fallback_reason(Err(err)))
}

#[cfg(test)]
mod tests;
