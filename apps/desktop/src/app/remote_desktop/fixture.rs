//! Test-only WebView2 origin. All requests, including WebView-managed
//! authentication headers, are confined to our private loopback fixture.
use super::*;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::PathBuf,
};
use wry::http::{Request, Response};

pub(super) const ORIGIN: &str = "https://coduxchart.localhost:8443";

fn fixture_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("CODUX_MACHINE_SMOKE_ROOT").unwrap()).join("media")
}

pub(super) fn builder<'a>(builder: wry::WebViewBuilder<'a>) -> wry::WebViewBuilder<'a> {
    use wry::WebViewBuilderExtWindows;
    let port = std::fs::read_to_string(fixture_dir().join("port"))
        .unwrap()
        .parse::<u16>()
        .unwrap();
    builder
        .with_https_scheme(true)
        .with_asynchronous_custom_protocol("coduxchart".into(), move |_, req, responder| {
            codux_runtime::async_runtime::spawn_blocking(move || {
                let response = forward(port, req)
                    .unwrap_or_else(|| Response::builder().status(502).body(vec![]).unwrap());
                responder.respond(response);
            });
        })
}

fn forward(port: u16, r: Request<Vec<u8>>) -> Option<Response<Vec<u8>>> {
    let uri = r.uri();
    if uri.host() != Some("localhost")
        || uri.port_u16() != Some(8443)
        || !uri.path().starts_with("/codux/")
    {
        return None;
    }
    // One failed navigation before any response from the viewer. Retrying
    // must retire the unconsumed ticket, not reload the original WebView.
    if uri.path().ends_with('/')
        && r.headers().contains_key("authorization")
        && std::fs::remove_file(fixture_dir().join("fail-once")).is_ok()
    {
        std::fs::write(fixture_dir().join("failed"), b"502").ok()?;
        return None;
    }
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).ok()?;
    let path = uri.path_and_query()?.as_str();
    write!(stream,"{} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n",
        r.method(),r.body().len()).ok()?;
    for header in [
        "content-type",
        "cookie",
        "authorization",
        "x-codux-epoch",
        "origin",
    ] {
        if let Some(value) = r.headers().get(header) {
            write!(stream, "{header}: {}\r\n", value.to_str().ok()?).ok()?;
        }
    }
    stream.write_all(b"\r\n").ok()?;
    stream.write_all(r.body()).ok()?;
    let mut bytes = vec![];
    stream.read_to_end(&mut bytes).ok()?;
    let start = bytes.windows(4).position(|w| w == b"\r\n\r\n")?;
    let mut fields = std::str::from_utf8(&bytes[..start]).ok()?.lines();
    let status = fields
        .next()?
        .split_whitespace()
        .nth(1)?
        .parse::<u16>()
        .ok()?;
    let mut response = Response::builder().status(status);
    for field in fields {
        let (key, value) = field.split_once(':')?;
        if !key.eq_ignore_ascii_case("connection") {
            response = response.header(key, value.trim())
        }
    }
    if status != 200 || uri.path().contains("/api/") || uri.path().ends_with('/') {
        let step = if uri.path().ends_with('/') {
            "launch"
        } else if uri.path().ends_with("/offer") {
            "offer"
        } else if uri.path().ends_with("/control") {
            "control"
        } else if uri.path().ends_with("/status") {
            "status"
        } else {
            "asset"
        };
        eprintln!(
            "synthetic {step} {status} has_auth={} has_cookie={}",
            r.headers().contains_key("authorization"),
            r.headers().contains_key("cookie")
        );
    }
    response.body(bytes[start + 4..].to_vec()).ok()
}

impl CoduxApp {
    pub(in crate::app) fn chart_start(
        &mut self,
        password: &mut Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.machine.desktop.view.is_some() {
            return true;
        }
        if self.machine.desktop.opening || self.machine.desktop.mounting {
            return false;
        }
        if self.machine.desktop.error == Some(DesktopState::PasswordRequired) {
            let password = password.take().expect("expected a single password prompt");
            self.machine.desktop.remember_password = true;
            self.open_desktop_with_password(Some(password), window, cx);
            return false;
        }
        let v = self
            .machine
            .desktop
            .viewer
            .as_ref()
            .expect("no managed launch");
        if fixture_dir().join("mac").is_file() {
            assert!(v.mac().is_some());
            assert_eq!(v.address(), "127.0.0.1");
        } else {
            assert_eq!(v.launch().origin, ORIGIN);
        }
        assert!(v.launch().ticket.is_some());
        self.mount_desktop(window, cx);
        // The foreground task creates WebView2 after this GPUI update returns.
        // Poll for the mounted view without consuming the ticket a second time.
        assert!(self.machine.desktop.mounting);
        false
    }
    pub(in crate::app) fn chart_retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        assert_eq!(self.chart_phase(), "mounted");
        let generation = self.machine.desktop.generation;
        self.retry_remote_desktop(window, cx);
        assert_ne!(generation, self.machine.desktop.generation);
        assert!(self.machine.desktop.view.is_none());
        assert!(self.machine.desktop.closing.is_some());
    }
    pub(in crate::app) fn chart_phase(&self) -> &'static str {
        let d = &self.machine.desktop;
        if matches!(d.error, Some(DesktopState::Unauthorized)) {
            assert!(d.view.is_none() && d.viewer.is_none());
            return "unauthorized";
        }
        if d.notice == Some(Notice::ControlUnconfirmed) {
            return "unconfirmed";
        }
        if d.notice == Some(Notice::Closed) {
            return "closed";
        }
        if d.control.pending.is_some() {
            return "pending";
        }
        if d.control.ready {
            return if d.control.controlling {
                "controlling"
            } else {
                "watching"
            };
        }
        if d.control.frame {
            return "frame";
        }
        if d.control.authorized {
            return "authorized";
        }
        if d.view.is_some() {
            return "mounted";
        }
        "idle"
    }
    pub(in crate::app) fn chart_visible(&self, cx: &App) -> bool {
        self.machine
            .desktop
            .view
            .as_ref()
            .is_some_and(|e| e.read(cx).visible())
    }
    pub(in crate::app) fn chart_change(&mut self, cx: &mut Context<Self>) {
        self.change_desktop_control(cx);
    }
    pub(in crate::app) fn chart_drag(&self, cx: &App) {
        let script = r#"
        (()=>{
          const stage = document.getElementById('stage');
          const rect = stage.getBoundingClientRect();
          stage.focus();
          stage.dispatchEvent(new KeyboardEvent('keydown',{bubbles:true,code:'ControlLeft',key:'Control',ctrlKey:true}));
          stage.dispatchEvent(new MouseEvent('mousedown',{bubbles:true,buttons:1,button:0,ctrlKey:true,
            clientX:rect.x+rect.width/2,clientY:rect.y+rect.height/2}));
        })()"#;
        self.machine
            .desktop
            .view
            .as_ref()
            .unwrap()
            .read(cx)
            .raw()
            .evaluate_script(script)
            .unwrap();
    }
}
