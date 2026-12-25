//! Minimal Objective-C bridge. Prompting is exclusively a local settings action.
use super::server::Event;
use std::ffi::c_void;
use tokio::sync::oneshot;

type Frame = oneshot::Sender<Vec<u8>>;
unsafe extern "C" {
    fn codux_mac_allowed(input: bool, prompt: bool) -> bool;
    fn codux_mac_capture() -> *mut c_void;
    fn codux_mac_next(
        capture: *mut c_void,
        width: u32,
        height: u32,
        context: *mut c_void,
        callback: extern "C" fn(*mut c_void, *const u8, usize),
    );
    fn codux_mac_stop(capture: *mut c_void);
    fn codux_mac_event(
        kind: u8,
        x: f64,
        y: f64,
        code: u8,
        mods: u8,
        down: bool,
        clicks: u8,
        dx: i32,
        dy: i32,
    );
}
pub fn permission_granted(input: bool) -> bool {
    unsafe { codux_mac_allowed(input, false) }
}
pub fn request_permission(input: bool) {
    if !unsafe { codux_mac_allowed(input, true) } {
        let pane = if input {
            "Privacy_Accessibility"
        } else {
            "Privacy_ScreenCapture"
        };
        let _ = std::process::Command::new("/usr/bin/open")
            .arg(format!(
                "x-apple.systempreferences:com.apple.preference.security?{pane}"
            ))
            .status();
    }
}
pub(super) fn screen_allowed() -> bool {
    unsafe { codux_mac_allowed(false, false) }
}
pub(super) fn control_allowed() -> bool {
    unsafe { codux_mac_allowed(true, false) }
}

pub(super) struct Capture(*mut c_void);
// The retained object only queues work to its private serial dispatch queue.
unsafe impl Send for Capture {}
unsafe impl Sync for Capture {}

extern "C" fn deliver(context: *mut c_void, data: *const u8, len: usize) {
    // Each native request consumes its callback once, including cancellation.
    let tx = unsafe { Box::from_raw(context.cast::<Frame>()) };
    if !data.is_null() && len > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(data, len) };
        let _ = tx.send(bytes.to_vec());
    }
}

impl Capture {
    pub(super) fn new() -> Self {
        Self(unsafe { codux_mac_capture() })
    }
    pub(super) async fn frame(&self, width: u32, height: u32) -> Option<Vec<u8>> {
        let (tx, rx) = oneshot::channel();
        unsafe {
            codux_mac_next(
                self.0,
                width,
                height,
                Box::into_raw(Box::new(tx)).cast(),
                deliver,
            );
        }
        rx.await.ok()
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        unsafe { codux_mac_stop(self.0) }
    }
}

pub(super) fn post(event: &Event) {
    let (kind, x, y, code, mods, down, clicks, dx, dy) = match *event {
        Event::Key { code, down, mods } => (0, 0., 0., code, mods, down, 0, 0, 0),
        Event::Move {
            x,
            y,
            buttons,
            mods,
        } => (1, x, y, buttons, mods, false, 0, 0, 0),
        Event::Button {
            x,
            y,
            button,
            down,
            clicks,
            mods,
        } => (2, x, y, button, mods, down, clicks, 0, 0),
        Event::Wheel { x, y, dx, dy, mods } => (3, x, y, 0, mods, false, 0, dx, dy),
        _ => return,
    };
    unsafe {
        codux_mac_event(
            kind,
            x.clamp(0., 1.),
            y.clamp(0., 1.),
            code,
            mods,
            down,
            clicks,
            dx,
            dy,
        )
    }
}
