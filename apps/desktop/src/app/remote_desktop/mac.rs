//! Local viewer only. The Mac never supplies HTML, scripts or a web URL.
use super::*;
use codux_runtime::remote::mac_desktop::Viewer;
use std::sync::Arc;
use wry::http::Response;

pub(super) fn build(
    handle: &impl raw_window_handle::HasWindowHandle,
    viewer: Arc<Viewer>,
    launch: &str,
    tx: flume::Sender<ViewerEvent>,
) -> Option<wry::WebView> {
    #[cfg(windows)]
    use wry::WebViewBuilderExtWindows;
    let builder = wry::WebViewBuilder::new()
        .with_incognito(true)
        .with_focused(false);
    #[cfg(windows)]
    let builder = builder.with_https_scheme(true);
    let scheme = if cfg!(windows) {
        "https://coduxmac.localhost"
    } else {
        "coduxmac://localhost"
    };
    let path = format!("/codux/{launch}/");
    let root = format!("{scheme}{path}");
    let allowed = root.clone();
    let id = launch.to_string();
    let expected = root.clone();
    builder
        .with_navigation_handler(move |url| url == "about:blank" || url == allowed)
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            if req.uri().to_string() == expected
                && let Ok(event) = serde_json::from_str::<ViewerEvent>(req.body())
                && event.launch_id == id
            {
                let _ = tx.send(event);
            }
        })
        .with_asynchronous_custom_protocol("coduxmac".into(), move |_, req, responder| {
            let route = req
                .uri()
                .path()
                .strip_prefix(&path)
                .unwrap_or("?")
                .to_owned();
            let viewer = viewer.clone();
            codux_runtime::async_runtime::spawn(async move {
                let reply = Response::builder()
                    .header("Cache-Control", "no-store")
                    .header("X-Content-Type-Options", "nosniff");
                let (status, mime, data) = match (req.method().as_str(), route.as_str()) {
                    ("GET", "") => (
                        200,
                        "text/html; charset=utf-8",
                        include_bytes!("mac.html").to_vec(),
                    ),
                    ("GET", "frame" | "state") | ("POST", "input") => {
                        let mut frame = vec![b'f'];
                        let bytes = if route == "frame" {
                            let mut size = req.uri().query().unwrap_or_default().split('x');
                            for _ in 0..2 {
                                frame.extend_from_slice(
                                    &size
                                        .next()
                                        .and_then(|s| s.parse::<u32>().ok())
                                        .unwrap_or_default()
                                        .to_be_bytes(),
                                );
                            }
                            &frame[..]
                        } else if route == "input" {
                            req.body().as_slice()
                        } else {
                            route.as_bytes()
                        };
                        let mime = if route == "frame" {
                            "video/h264"
                        } else {
                            "application/json"
                        };
                        match viewer.request(bytes).await {
                            Some(data) if route == "frame" && data.is_empty() => {
                                (503, "text/plain", vec![])
                            }
                            Some(data) => (200, mime, data),
                            None => (502, "text/plain", vec![]),
                        }
                    }
                    _ => (404, "text/plain", vec![]),
                };
                responder.respond(
                    reply
                        .status(status)
                        .header("Content-Type", mime)
                        .body(data)
                        .unwrap(),
                );
            });
        })
        .with_url(root)
        .build_as_child(handle)
        .ok()
}
