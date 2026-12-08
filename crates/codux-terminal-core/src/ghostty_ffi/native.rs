use super::{FfiError, c_void};
use std::ffi::CStr;

#[cfg(any(target_os = "windows", target_os = "linux"))]
pub(super) use dynamic::Library;

#[cfg(any(target_os = "windows", target_os = "linux"))]
mod dynamic {
    use super::*;
    use std::{path::Path, ptr::NonNull};

    pub(in crate::ghostty_ffi) struct Library(NonNull<c_void>);

    impl Library {
        pub(in crate::ghostty_ffi) fn open_default() -> Result<Self, FfiError> {
            let exe = std::env::current_exe().map_err(|_| FfiError::LibraryUnavailable)?;
            let dir = exe.parent().ok_or(FfiError::LibraryUnavailable)?;
            #[cfg(target_os = "windows")]
            let name = "ghostty-vt.dll";
            #[cfg(target_os = "linux")]
            let name = "libghostty-vt.so";
            Self::open_at(&dir.join(name))
        }

        pub(in crate::ghostty_ffi) fn open_at(path: &Path) -> Result<Self, FfiError> {
            if !path.is_absolute() || !path.is_file() {
                return Err(FfiError::LibraryUnavailable);
            }
            NonNull::new(platform::open(path)?)
                .map(Self)
                .ok_or(FfiError::LibraryUnavailable)
        }

        pub(in crate::ghostty_ffi) fn symbol(
            &self,
            name: &CStr,
        ) -> Result<*const c_void, FfiError> {
            let ptr = unsafe { platform::symbol(self.0.as_ptr(), name.as_ptr()) };
            if ptr.is_null() {
                Err(FfiError::SymbolUnavailable)
            } else {
                Ok(ptr)
            }
        }
    }

    impl Drop for Library {
        fn drop(&mut self) {
            unsafe { platform::close(self.0.as_ptr()) };
        }
    }

    #[cfg(target_os = "windows")]
    mod platform {
        use super::*;
        use std::{ffi::c_char, os::windows::ffi::OsStrExt};

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *const c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }

        pub(super) fn open(path: &Path) -> Result<*mut c_void, FfiError> {
            let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
            if wide.contains(&0) {
                return Err(FfiError::LibraryUnavailable);
            }
            wide.push(0);
            // Search only the DLL directory and System32 for dependencies.
            // Explicit runtime loading allows a missing DLL to fall back.
            const LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR: u32 = 0x100;
            const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
            Ok(unsafe {
                LoadLibraryExW(
                    wide.as_ptr(),
                    std::ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            })
        }

        pub(super) unsafe fn symbol(module: *mut c_void, name: *const c_char) -> *const c_void {
            unsafe { GetProcAddress(module, name) }
        }

        pub(super) unsafe fn close(module: *mut c_void) {
            unsafe { FreeLibrary(module) };
        }
    }

    #[cfg(target_os = "linux")]
    mod platform {
        use super::*;
        use std::{
            ffi::{CString, c_char, c_int},
            os::unix::ffi::OsStrExt,
        };

        #[link(name = "dl")]
        unsafe extern "C" {
            fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
            fn dlsym(module: *mut c_void, name: *const c_char) -> *const c_void;
            fn dlclose(module: *mut c_void) -> c_int;
        }

        pub(super) fn open(path: &Path) -> Result<*mut c_void, FfiError> {
            let path = CString::new(path.as_os_str().as_bytes())
                .map_err(|_| FfiError::LibraryUnavailable)?;
            // RTLD_NOW | RTLD_LOCAL: resolve all imports without exporting symbols.
            Ok(unsafe { dlopen(path.as_ptr(), 2) })
        }

        pub(super) unsafe fn symbol(module: *mut c_void, name: *const c_char) -> *const c_void {
            unsafe { dlsym(module, name) }
        }

        pub(super) unsafe fn close(module: *mut c_void) {
            unsafe { dlclose(module) };
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub(super) struct Library;

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
impl Library {
    pub(super) fn open_default() -> Result<Self, FfiError> {
        #[cfg(all(target_os = "macos", ghostty_vt_static))]
        return Ok(Self);
        #[cfg(not(all(target_os = "macos", ghostty_vt_static)))]
        Err(FfiError::LibraryUnavailable)
    }

    pub(super) fn symbol(&self, _name: &CStr) -> Result<*const c_void, FfiError> {
        #[cfg(all(target_os = "macos", ghostty_vt_static))]
        {
            use super::{Handle, c_char, c_int};
            unsafe extern "C" {
                fn ghostty_version() -> *const c_char;
                fn ghostty_build_info(key: c_int, out: *mut c_void) -> c_int;
                fn ghostty_terminal_new(
                    alloc: *const c_void,
                    out: *mut Handle,
                    cols: u16,
                    rows: u16,
                ) -> c_int;
                fn ghostty_terminal_free(terminal: Handle);
                fn ghostty_terminal_set(
                    terminal: Handle,
                    key: c_int,
                    value: *const c_void,
                ) -> c_int;
                fn ghostty_terminal_vt_write(terminal: Handle, data: *const u8, len: usize);
            }
            return match _name.to_bytes() {
                b"ghostty_version" => Ok(ghostty_version as *const c_void),
                b"ghostty_build_info" => Ok(ghostty_build_info as *const c_void),
                b"ghostty_terminal_new" => Ok(ghostty_terminal_new as *const c_void),
                b"ghostty_terminal_free" => Ok(ghostty_terminal_free as *const c_void),
                b"ghostty_terminal_set" => Ok(ghostty_terminal_set as *const c_void),
                b"ghostty_terminal_vt_write" => Ok(ghostty_terminal_vt_write as *const c_void),
                _ => super::core::static_symbol(_name),
            };
        }
        #[cfg(not(all(target_os = "macos", ghostty_vt_static)))]
        Err(FfiError::SymbolUnavailable)
    }
}
