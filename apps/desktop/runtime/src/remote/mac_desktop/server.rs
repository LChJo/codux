use super::*;
use crate::async_runtime;
use codux_protocol::desktop::*;
use parking_lot::Mutex;
use serde::Deserialize;
use serde_json::json;
#[cfg(feature = "smoke-loopback")]
use std::path::PathBuf;
use std::sync::Arc;
use tokio::task::JoinSet;

#[derive(Clone)]
pub(crate) enum Source {
    #[cfg(target_os = "macos")]
    Screen,
    #[cfg(feature = "smoke-loopback")]
    Fixture(PathBuf),
}

impl Source {
    fn ip(&self) -> Result<Ipv4Addr, &'static str> {
        match self {
            #[cfg(feature = "smoke-loopback")]
            Self::Fixture(_) => Ok(Ipv4Addr::LOCALHOST),
            #[cfg(target_os = "macos")]
            Self::Screen => {
                if !native::screen_allowed() {
                    return Err(SCREEN_PERMISSION);
                }
                lan_addresses().into_iter().next().ok_or(MAC_NETWORK)
            }
        }
    }

    fn can_control(&self) -> bool {
        match self {
            #[cfg(feature = "smoke-loopback")]
            Self::Fixture(_) => true,
            #[cfg(target_os = "macos")]
            Self::Screen => native::control_allowed(),
        }
    }

    fn post(&self, event: &Event) {
        match self {
            #[cfg(target_os = "macos")]
            Self::Screen => native::post(event),
            #[cfg(feature = "smoke-loopback")]
            Self::Fixture(dir) => {
                use std::io::Write;
                let kind = match event {
                    Event::Key { down: true, .. } => "keydown",
                    Event::Key { .. } => "keyup",
                    Event::Button { down: true, .. } => "down",
                    Event::Button { .. } => "up",
                    _ => return,
                };
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("received.txt"))
                    .unwrap();
                writeln!(file, "{kind}").unwrap();
            }
        }
    }
}

#[derive(Deserialize, Clone)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[serde(tag = "type", rename_all = "camelCase")]
pub(super) enum Event {
    Move {
        x: f64,
        y: f64,
        buttons: u8,
        mods: u8,
    },
    Button {
        x: f64,
        y: f64,
        button: u8,
        down: bool,
        clicks: u8,
        mods: u8,
    },
    Wheel {
        x: f64,
        y: f64,
        dx: i32,
        dy: i32,
        mods: u8,
    },
    Key {
        code: u8,
        down: bool,
        mods: u8,
    },
    Blur,
    #[serde(rename = "control.release")]
    Release,
    #[serde(rename = "control.acquire")]
    Acquire,
}

#[derive(Deserialize)]
struct Command {
    epoch: u32,
    #[serde(flatten)]
    event: Event,
}

struct Control {
    source: Source,
    epoch: u32,
    controlling: bool,
    held: Vec<Event>,
}

impl Control {
    fn reply(&self) -> Vec<u8> {
        json!({"epoch":self.epoch,"controlling":self.controlling,
            "canControl":self.source.can_control()})
        .to_string()
        .into_bytes()
    }
    fn apply(&mut self, cmd: Command) -> Option<Vec<u8>> {
        if self.epoch != cmd.epoch {
            return None;
        }
        match cmd.event {
            Event::Release if self.controlling => {
                self.release();
                self.controlling = false;
                self.epoch = self.epoch.checked_add(1)?;
            }
            Event::Acquire if !self.controlling && self.source.can_control() => {
                self.controlling = true;
                self.epoch = self.epoch.checked_add(1)?;
            }
            Event::Release | Event::Acquire => return None,
            Event::Blur => self.release(),
            _ if !self.controlling || !self.source.can_control() => return None,
            event => {
                match event {
                    Event::Key { code, down, .. } => {
                        self.held
                            .retain(|e| !matches!(e,Event::Key{code:c,..} if *c==code));
                        if down {
                            self.held.push(Event::Key {
                                code,
                                down: false,
                                mods: 0,
                            });
                        }
                    }
                    Event::Button {
                        x, y, button, down, ..
                    } => {
                        self.held
                            .retain(|e| !matches!(e,Event::Button{button:b,..} if *b==button));
                        if down {
                            self.held.push(Event::Button {
                                x,
                                y,
                                button,
                                down: false,
                                clicks: 1,
                                mods: 0,
                            });
                        }
                    }
                    Event::Move { x, y, .. } => {
                        for e in &mut self.held {
                            if let Event::Button { x: a, y: b, .. } = e {
                                *a = x;
                                *b = y;
                            }
                        }
                    }
                    _ => {}
                }
                self.source.post(&event);
                return Some(b"true".to_vec());
            }
        }
        Some(self.reply())
    }
    fn release(&mut self) {
        for event in self.held.drain(..).rev() {
            self.source.post(&event);
        }
    }
}
impl Drop for Control {
    fn drop(&mut self) {
        self.release();
    }
}

type Grant = Arc<Mutex<Option<Control>>>;

pub(crate) struct Server {
    task: tokio::task::JoinHandle<()>,
    grant: Grant,
    _cancel: tokio::sync::oneshot::Sender<()>,
}

impl Server {
    pub(crate) fn start(
        source: Source,
        client: &str,
        launch: &mut DesktopLaunch,
    ) -> Result<Self, &'static str> {
        let peer = client
            .parse::<EndpointId>()
            .map_err(|_| PROVIDER_UNAVAILABLE)?;
        let ip = source.ip()?;
        let endpoint =
            async_runtime::block_on(endpoint(ip, SecretKey::generate())).ok_or(MAC_NETWORK)?;
        let socket = endpoint
            .bound_sockets()
            .into_iter()
            .next()
            .ok_or(MAC_NETWORK)?;
        launch.origin = format!("quic://{socket}");
        launch.ticket = Some(endpoint.id().to_string());
        let grant = Arc::new(Mutex::new(Some(Control {
            controlling: source.can_control(),
            source: source.clone(),
            epoch: 1,
            held: vec![],
        })));
        let state = grant.clone();
        let (cancel, mut cancelled) = tokio::sync::oneshot::channel();
        let task = async_runtime::spawn(async move {
            let connection = tokio::select! {
                result = accept(&endpoint,peer) => result,
                _ = &mut cancelled => None,
            };
            if let Some(connection) = connection {
                tokio::select! {
                    _ = serve(&connection, source, state.clone()) => {},
                    _ = cancelled => {},
                }
                connection.close(0u32.into(), b"desktop closed");
            }
            state.lock().take();
            endpoint.close().await;
        });
        Ok(Self {
            task,
            grant,
            _cancel: cancel,
        })
    }
    pub(crate) fn finished(&self) -> bool {
        self.task.is_finished()
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        // Revoke synchronously, including any held keys, before CLOSE is acknowledged.
        self.grant.lock().take();
        // Dropping the sender wakes both accept and serve. Let the endpoint
        // flush CONNECTION_CLOSE so a pending frame read ends immediately.
    }
}

async fn accept(endpoint: &Endpoint, peer: EndpointId) -> Option<Connection> {
    let mut pending = JoinSet::new();
    loop {
        tokio::select! {
            incoming = endpoint.accept() => {
                let incoming = incoming?;
                pending.spawn(async move { incoming.await.ok() });
            }
            result = pending.join_next(), if !pending.is_empty() => {
                if let Some(Ok(Some(connection))) = result {
                    if connection.remote_id() == peer { return Some(connection); }
                    connection.close(1u32.into(), b"wrong peer");
                }
            }
        }
    }
}

enum Frames {
    #[cfg(target_os = "macos")]
    Screen(native::Capture),
    #[cfg(feature = "smoke-loopback")]
    Fixture(PathBuf),
}

struct Session {
    grant: Grant,
    frames: Frames,
}

impl Session {
    async fn response(&self, bytes: &[u8]) -> Option<Vec<u8>> {
        match bytes {
            [b'f', ..] if bytes.len() == 9 => match &self.frames {
                #[cfg(feature = "smoke-loopback")]
                Frames::Fixture(dir) => std::fs::read(dir.join("frame.h264")).ok(),
                #[cfg(target_os = "macos")]
                Frames::Screen(capture) => {
                    let width = u32::from_be_bytes(bytes[1..5].try_into().ok()?);
                    let height = u32::from_be_bytes(bytes[5..9].try_into().ok()?);
                    let frame = capture.frame(width, height).await;
                    if frame.is_none() {
                        crate::runtime_trace::runtime_trace("mac-desktop", "host capture failed");
                    }
                    // Send an explicit empty FIN on failure. Older viewers
                    // already reject empty frames and will close safely.
                    Some(frame.unwrap_or_default())
                }
            },
            b"state" => Some(self.grant.lock().as_ref()?.reply()),
            _ => {
                let command = serde_json::from_slice(bytes).ok()?;
                self.grant.lock().as_mut()?.apply(command)
            }
        }
    }
}

async fn serve(connection: &Connection, source: Source, grant: Grant) {
    // Only an authenticated viewer starts capture. One encoder per launch,
    // with independent streams for video and ordered input acknowledgements.
    let frames = match source {
        #[cfg(target_os = "macos")]
        Source::Screen => Frames::Screen(native::Capture::new()),
        #[cfg(feature = "smoke-loopback")]
        Source::Fixture(dir) => Frames::Fixture(dir),
    };
    let session = Arc::new(Session { grant, frames });
    let mut requests = JoinSet::new();
    loop {
        tokio::select! {
            stream = connection.accept_bi() => {
                let Ok((mut send, mut recv)) = stream else { break };
                let session = session.clone();
                requests.spawn(async move {
                    let bytes = recv.read_to_end(usize::MAX).await.ok()?;
                    let reply = session.response(&bytes).await?;
                    if session.grant.lock().is_none() { return None; }
                    send.write_all(&reply).await.ok()?;
                    send.finish().ok()
                });
            }
            _ = requests.join_next(), if !requests.is_empty() => {}
        }
    }
}

#[cfg(all(test, feature = "smoke-loopback"))]
mod tests {
    use super::*;
    #[test]
    fn mac_desktop_pins_viewer_rejects_stale_input_and_releases_on_revoke() {
        let dir = std::env::temp_dir().join(format!("codux-mac-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let frame = vec![7; 8 * 1024 * 1024 + 1];
        std::fs::write(dir.join("frame.h264"), &frame).unwrap();
        let mut launch = DesktopLaunch {
            host_id: "host".into(),
            runtime_instance_id: "runtime".into(),
            launch_id: uuid::Uuid::new_v4().to_string(),
            mode: DesktopMode::Managed,
            origin: String::new(),
            ticket: None,
        };
        let key = ClientKey::new();
        let server = Server::start(Source::Fixture(dir.clone()), &key.id(), &mut launch).unwrap();
        let viewer = key.viewer(&launch).unwrap();
        let stranger = ClientKey::new().viewer(&launch).unwrap();
        async_runtime::block_on(async {
            tokio::time::timeout(std::time::Duration::from_secs(20), async {
                let get = b"f\0\0\0\0\0\0\0\0";
                assert!(stranger.request(get).await.is_none());
                assert_eq!(viewer.request(get).await.unwrap(), frame);
                std::fs::write(dir.join("frame.h264"), []).unwrap();
                assert_eq!(viewer.request(get).await, Some(vec![]));
                let down = br#"{"type":"key","code":59,"mods":2,"down":true,"epoch":1}"#;
                assert!(viewer.request(down).await.is_some());
                assert!(
                    viewer
                        .request(br#"{"type":"control.release","epoch":1}"#)
                        .await
                        .is_some()
                );
                assert!(viewer.request(down).await.is_none());
                assert!(
                    viewer
                        .request(br#"{"type":"key","code":1,"mods":0,"down":true,"epoch":2}"#)
                        .await
                        .is_none()
                );
                assert!(
                    viewer
                        .request(br#"{"type":"control.acquire","epoch":2}"#)
                        .await
                        .is_some()
                );
                assert!(viewer.request(down).await.is_none());
                assert!(
                    viewer
                        .request(br#"{"type":"key","code":0,"mods":0,"down":true,"epoch":3}"#)
                        .await
                        .is_some()
                );
                drop(server);
                assert!(viewer.request(get).await.is_none());
            })
            .await
            .unwrap();
        });
        assert_eq!(
            std::fs::read_to_string(dir.join("received.txt"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["keydown", "keyup", "keydown", "keyup"]
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
