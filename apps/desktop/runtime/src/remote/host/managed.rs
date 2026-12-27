//! Managed desktop grants for TailRemote and native macOS capture.
//! Inherited, private pipes have no discoverable listener and die with Codux.
#[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
use crate::remote::mac_desktop::server::{Server, Source};
use codux_protocol::{RemotePeerRoute, desktop::*};
use rand::{RngCore, rngs::OsRng};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
};
use uuid::Uuid;

const UPSTREAM: &str = "f35f2523b973c085f096e1505306072e11428e99";
const EXE: &str = "CoduxTailRemote.exe";
const PATCH: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../tools/tailremote/upstream.patch"
));

fn package_files(root: &Path) -> Option<HashSet<String>> {
    let mut dirs = vec![root.to_owned()];
    let mut files = HashSet::new();
    while let Some(path) = dirs.pop() {
        let metadata = std::fs::symlink_metadata(&path).ok()?;
        if metadata.is_symlink() {
            return None;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            // A junction is a reparse point even when it is not a symlink.
            if metadata.file_attributes() & 0x400 != 0 {
                return None;
            }
        }
        if metadata.is_dir() {
            for item in std::fs::read_dir(path).ok()? {
                dirs.push(item.ok()?.path());
            }
        } else if metadata.is_file() {
            let name = path.strip_prefix(root).ok()?.to_str()?.replace('\\', "/");
            if !files.insert(name) {
                return None;
            }
        } else {
            return None;
        }
    }
    Some(files)
}

pub(super) fn provider() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let path = std::env::current_exe().ok()?.parent()?.join("tailremote");
    (path.join(EXE).is_file() && path.join("manifest.json").is_file()).then_some(path)
}

// The manifest belongs to the local installation. A remote request never
// chooses an executable, asset path, command argument or download location.
fn validate(path: &Path) -> Option<()> {
    let mut installed = package_files(path)?;
    if !installed.remove("manifest.json") {
        return None;
    }
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(path.join("manifest.json")).ok()?).ok()?;
    if manifest["upstream"] != UPSTREAM
        || manifest["protocol"] != 1
        || manifest["patch"] != format!("{:x}", Sha256::digest(PATCH))
    {
        return None;
    }
    let files = manifest["files"].as_object()?;
    if files.len() != installed.len() || !files.keys().all(|name| installed.contains(name)) {
        return None;
    }
    for required in [
        EXE,
        "Web/index.html",
        "Web/codux.js",
        "Web/source.zip",
        "LICENSE",
        "THIRD_PARTY_LICENSES.md",
    ] {
        if !files.contains_key(required) {
            return None;
        }
    }
    for (name, hash) in files {
        if Path::new(name)
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
        {
            return None;
        }
        let file = path.join(name);
        if file.is_symlink()
            || !file
                .canonicalize()
                .ok()?
                .starts_with(path.canonicalize().ok()?)
        {
            return None;
        }
        let bytes = std::fs::read(file).ok()?;
        if hash.as_str()? != format!("{:x}", Sha256::digest(bytes)) {
            return None;
        }
    }
    Some(())
}

use crate::remote::controller::DEFAULT_REQUEST_TIMEOUT;

fn new_ticket() -> Result<String, &'static str> {
    let mut bytes = [0u8; 32];
    OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| PROVIDER_UNAVAILABLE)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

struct Pipe {
    child: Child,
    output: mpsc::Receiver<String>,
    origin: String,
}

impl Pipe {
    fn start(origin: &str, fixture: Option<&Path>) -> Result<Self, &'static str> {
        let command = if let Some(path) = fixture {
            // Only an isolated smoke-loopback host can set Registry::fixture.
            if !cfg!(feature = "smoke-loopback") {
                return Err(PROVIDER_UNAVAILABLE);
            }
            let mut program = Command::new(path);
            program.arg("--pipe-fixture");
            program
        } else {
            let path = provider().ok_or(PROVIDER_UNAVAILABLE)?;
            validate(&path).ok_or(INVALID_PACKAGE)?;
            let mut program = Command::new(path.join(EXE));
            program.current_dir(path);
            program
        };
        let mut pipe = Self::spawn(command, origin)?;
        match pipe
            .exchange(json!({"type":"codux.desktop.bind.v1","origin":origin}))
            .as_deref()
        {
            Some(line)
                if line == "codux.desktop.ready.v1"
                    || line.starts_with("codux.desktop.ready.v1 ") =>
            {
                let returned = line
                    .strip_prefix("codux.desktop.ready.v1")
                    .unwrap_or_default()
                    .trim();
                let ready_origin = if returned.is_empty() {
                    origin.to_string()
                } else {
                    returned.to_string()
                };
                if crate::remote::desktop_origin(&ready_origin).is_err() {
                    return Err(PROVIDER_UNAVAILABLE);
                }
                pipe.origin = ready_origin;
                Ok(pipe)
            }
            Some("codux.desktop.routeUnavailable") => Err(ROUTE_UNAVAILABLE),
            Some("codux.desktop.bindFailed") => Err(BIND_FAILED),
            _ => Err(PROVIDER_UNAVAILABLE),
        }
    }

    fn spawn(mut command: Command, origin: &str) -> Result<Self, &'static str> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW for a console helper.
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| PROVIDER_UNAVAILABLE)?;
        let reader = BufReader::new(child.stdout.take().ok_or(PROVIDER_UNAVAILABLE)?);
        let (tx, output) = mpsc::channel();
        // The provider may exit during initialization or media negotiation.
        // Never hold the desktop registry indefinitely on a blocked read.
        let pipe = Self {
            child,
            output,
            origin: origin.into(),
        };
        std::thread::Builder::new()
            .name("codux-desktop-replies".into())
            .spawn(move || {
                for line in reader.lines().map_while(Result::ok) {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
            })
            .map_err(|_| PROVIDER_UNAVAILABLE)?;
        Ok(pipe)
    }

    #[cfg(target_os = "macos")]
    fn start_mac(
        mut command: Command,
        ip: std::net::Ipv4Addr,
        launch: &mut DesktopLaunch,
    ) -> Result<Self, &'static str> {
        command.arg("--codux");
        let mut pipe = Self::spawn(command, "")?;
        let ticket = new_ticket()?;
        let line = pipe
            .exchange(json!({
                "launchId": launch.launch_id,
                "address": ip,
                "ticket": ticket
            }))
            .ok_or(PROVIDER_UNAVAILABLE)?;
        match line.as_str() {
            "permission" => return Err(SCREEN_PERMISSION),
            "bindFailed" => return Err(MAC_NETWORK),
            _ => {}
        }
        let port = line
            .strip_prefix("ready ")
            .and_then(|s| s.parse::<u16>().ok())
            .filter(|port| *port >= 1024)
            .ok_or(PROVIDER_UNAVAILABLE)?;
        launch.origin = format!("http://{ip}:{port}");
        launch.ticket = Some(ticket);
        Ok(pipe)
    }

    fn call(&mut self, message: Value, expected: &str) -> bool {
        self.exchange(message).as_deref() == Some(expected)
    }

    fn exchange(&mut self, message: Value) -> Option<String> {
        let writer = self.child.stdin.as_mut()?;
        if serde_json::to_writer(&mut *writer, &message).is_err()
            || writer.write_all(b"\n").is_err()
            || writer.flush().is_err()
        {
            return None;
        }
        match self.output.recv_timeout(DEFAULT_REQUEST_TIMEOUT) {
            Ok(reply) => Some(reply),
            Err(_) => {
                // Only our own inherited child can hold these grants.
                let _ = self.child.kill();
                None
            }
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        // EOF revokes all remaining desktop grants before provider exit.
        drop(self.child.stdin.take());
        // The control pipe is non-inheritable and closes on normal shutdown.
        // Reap a stuck helper too, so an abandoned grant cannot keep streaming.
        if !matches!(
            self.output.recv_timeout(std::time::Duration::from_secs(3)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ) {
            let _ = self.child.kill();
        }
        let status = self.child.wait();
        crate::runtime_trace::runtime_trace(
            "remote-desktop",
            &format!(
                "managed helper stopped clean={}",
                status.is_ok_and(|s| s.success())
            ),
        );
    }
}

const LOCAL_DESKTOP_DEVICE: &str = "__local__";

fn local_route() -> RemotePeerRoute {
    RemotePeerRoute {
        transport_generation: 0,
        peer_id: 0,
    }
}

// A Mac launch owns exactly one provider. Dropping the owner stops only
// this native server or closes the private stdin of this specific process.
#[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
enum MacSession {
    Native(Server),
    #[cfg(target_os = "macos")]
    TailRemote(Pipe),
}

struct Owner {
    #[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
    mac: Option<MacSession>,
    route: RemotePeerRoute,
    device: String,
    binding: String,
}

#[derive(Default)]
pub(super) struct Registry {
    #[cfg(all(target_os = "macos", test, feature = "smoke-loopback"))]
    pub(super) tailremote_fixture: Option<PathBuf>,
    #[cfg(feature = "smoke-loopback")]
    pub(super) mac_fixture: Option<PathBuf>,
    #[cfg(feature = "smoke-loopback")]
    pub(super) isolated: bool,
    pipe: Option<Pipe>,
    active: HashMap<String, Owner>,
    lost: Vec<(String, String, RemotePeerRoute)>,
    closed: HashSet<(RemotePeerRoute, String)>,
    revisions: HashMap<String, Uuid>,
    #[cfg(feature = "smoke-loopback")]
    pub(super) fixture: Option<PathBuf>,
}

impl Registry {
    fn fixture(&self) -> Option<&Path> {
        #[cfg(feature = "smoke-loopback")]
        return self.fixture.as_deref();
        #[cfg(not(feature = "smoke-loopback"))]
        None
    }
    #[cfg(all(test, windows, feature = "smoke-loopback"))]
    pub(super) fn crash_fixture(&mut self) {
        assert!(self.fixture().is_some());
        self.pipe.as_mut().unwrap().child.kill().unwrap();
    }

    fn provider_failed(&mut self) {
        self.lost.extend(
            self.active
                .iter()
                .map(|(id, owner)| (owner.device.clone(), id.clone(), owner.route)),
        );
        self.stop_all();
    }

    pub(super) fn take_lost(&mut self) -> Vec<(String, String, RemotePeerRoute)> {
        #[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
        self.active.retain(|id, owner| {
            let ended = match &mut owner.mac {
                Some(MacSession::Native(server)) => server.finished(),
                #[cfg(target_os = "macos")]
                Some(MacSession::TailRemote(pipe)) => matches!(pipe.child.try_wait(), Ok(Some(_))),
                None => false,
            };
            if ended {
                self.lost
                    .push((owner.device.clone(), id.clone(), owner.route));
                self.closed.insert((owner.route, id.clone()));
                return false;
            }
            true
        });
        if self
            .pipe
            .as_mut()
            .is_some_and(|pipe| matches!(pipe.child.try_wait(), Ok(Some(_))))
        {
            self.provider_failed();
        }
        std::mem::take(&mut self.lost)
    }

    pub(super) fn installed(&self) -> bool {
        #[cfg(feature = "smoke-loopback")]
        if self.isolated {
            return self.mac() || self.fixture().is_some();
        }
        self.mac() || self.fixture().is_some() || provider().is_some()
    }
    pub(super) fn mac(&self) -> bool {
        #[cfg(feature = "smoke-loopback")]
        if self.isolated {
            return self.mac_fixture.is_some() || self.bundled_tailremote();
        }
        cfg!(target_os = "macos") && self.fixture().is_none()
    }
    pub(super) fn bundled_tailremote(&self) -> bool {
        #[cfg(feature = "smoke-loopback")]
        if self.isolated {
            #[cfg(all(target_os = "macos", test))]
            return self.tailremote_fixture.is_some();
            #[cfg(not(all(target_os = "macos", test)))]
            return false;
        }
        #[cfg(target_os = "macos")]
        return crate::remote::mac_desktop::tailremote::installed();
        #[cfg(not(target_os = "macos"))]
        false
    }

    #[cfg(target_os = "macos")]
    fn start_tailremote(&self, launch: &mut DesktopLaunch) -> Result<Pipe, &'static str> {
        use crate::remote::mac_desktop::{lan_addresses, tailremote};
        #[cfg(all(test, feature = "smoke-loopback"))]
        if self.isolated {
            let path = self
                .tailremote_fixture
                .as_ref()
                .ok_or(PROVIDER_UNAVAILABLE)?;
            return Pipe::start_mac(Command::new(path), [192, 168, 1, 75].into(), launch);
        }
        let started = lan_addresses()
            .into_iter()
            .next()
            .ok_or(MAC_NETWORK)
            .and_then(|ip| Pipe::start_mac(tailremote::command()?, ip, launch));
        let result = started.as_ref().err().copied().unwrap_or("ready");
        crate::runtime_trace::runtime_trace(
            "remote-desktop",
            &format!("macOS bundled TailRemote start result={result}"),
        );
        started
    }

    pub(super) fn sessions(&self, device: &str) -> Vec<(String, RemotePeerRoute)> {
        self.active
            .iter()
            .filter(|(_, o)| o.device == device)
            .map(|(id, o)| (id.clone(), o.route))
            .collect()
    }
    pub(super) fn count(&self, device: &str) -> usize {
        self.active.values().filter(|o| o.device == device).count()
    }
    pub(super) fn open(
        &mut self,
        device: &str,
        route: RemotePeerRoute,
        launch: &mut DesktopLaunch,
        client_key: Option<&str>,
        tailremote: bool,
    ) -> Result<(), &'static str> {
        if tailremote && (client_key.is_some() || !self.bundled_tailremote() || !self.mac()) {
            return Err(PROVIDER_UNAVAILABLE);
        }
        #[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
        if self.mac() {
            let id = launch.launch_id.clone();
            if self.active.contains_key(&id) || self.closed.contains(&(route, id.clone())) {
                return Err(PROVIDER_UNAVAILABLE);
            }
            let session = match () {
                #[cfg(target_os = "macos")]
                () if tailremote => MacSession::TailRemote(self.start_tailremote(launch)?),
                () => {
                    let source = match () {
                        #[cfg(feature = "smoke-loopback")]
                        () if self.isolated => {
                            Source::Fixture(self.mac_fixture.clone().ok_or(PROVIDER_UNAVAILABLE)?)
                        }
                        #[cfg(target_os = "macos")]
                        () => Source::Screen,
                        #[cfg(not(target_os = "macos"))]
                        () => return Err(PROVIDER_UNAVAILABLE),
                    };
                    MacSession::Native(Server::start(
                        source,
                        client_key.ok_or(PROVIDER_UNAVAILABLE)?,
                        launch,
                    )?)
                }
            };
            self.active.insert(
                id,
                Owner {
                    route,
                    device: device.into(),
                    binding: String::new(),
                    mac: Some(session),
                },
            );
            return Ok(());
        }
        let _ = client_key;
        self.open_for(device, route, launch)
    }

    pub(super) fn open_local(&mut self, launch: &mut DesktopLaunch) -> Result<(), &'static str> {
        self.open_for(LOCAL_DESKTOP_DEVICE, local_route(), launch)
    }

    fn open_for(
        &mut self,
        device: &str,
        route: RemotePeerRoute,
        launch: &mut DesktopLaunch,
    ) -> Result<(), &'static str> {
        let id = &launch.launch_id;
        if self.active.contains_key(id) || self.closed.contains(&(route, id.clone())) {
            return Err(PROVIDER_UNAVAILABLE);
        }
        if self.fixture().is_some()
            && self
                .pipe
                .as_ref()
                .is_some_and(|pipe| pipe.origin != launch.origin)
        {
            self.stop_all()
        }
        if self.pipe.is_none() {
            self.pipe = Some(Pipe::start(&launch.origin, self.fixture())?);
        }
        let pipe = self.pipe.as_mut().ok_or(PROVIDER_UNAVAILABLE)?;
        // The real provider chooses its LAN address; fixtures may echo the hint.
        launch.origin = pipe.origin.clone();
        let revision = self
            .revisions
            .entry(device.into())
            .or_insert_with(Uuid::new_v4);
        let binding = json!([
            launch.host_id,
            launch.runtime_instance_id,
            route.transport_generation,
            route.peer_id,
            device,
            revision.to_string()
        ])
        .to_string();
        let ticket = new_ticket()?;
        if !pipe.call(
            json!({"type":"open","owner":binding,"launchId":id,"ticket":ticket}),
            "ok",
        ) {
            self.provider_failed();
            return Err(PROVIDER_UNAVAILABLE);
        }
        self.active.insert(
            id.clone(),
            Owner {
                #[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
                mac: None,
                route,
                device: device.into(),
                binding,
            },
        );
        launch.ticket = Some(ticket);
        Ok(())
    }
    pub(super) fn close(&mut self, device: &str, route: RemotePeerRoute, id: &str) -> bool {
        if let Some(owner) = self.active.get(id) {
            if owner.route != route || owner.device != device {
                return false;
            }
            if !self.mac()
                && !self.pipe.as_mut().is_some_and(|pipe| {
                    pipe.call(
                        json!({"type":"close","owner":owner.binding,"launchId":id}),
                        "ok",
                    )
                })
            {
                self.provider_failed();
                return false;
            }
            self.active.remove(id);
        }
        // A cancelled open and its close can arrive in either order.
        self.closed.insert((route, id.to_string()));
        if self.active.is_empty() {
            self.pipe = None
        }
        true
    }

    pub(super) fn close_local(&mut self, id: &str) -> bool {
        self.close(LOCAL_DESKTOP_DEVICE, local_route(), id)
    }

    pub(super) fn retire(&mut self, device: &str, route: Option<RemotePeerRoute>) {
        let matches = self
            .active
            .iter()
            .filter(|(_, o)| o.device == device && route.is_none_or(|r| r == o.route))
            .map(|(id, o)| (id.clone(), o.route))
            .collect::<Vec<_>>();
        for (id, r) in matches {
            self.close(device, r, &id);
        }
        if let Some(route) = route {
            self.closed.retain(|(r, _)| *r != route)
        } else {
            self.revisions.remove(device);
        }
    }

    pub(super) fn stop_all(&mut self) {
        for (id, owner) in self.active.drain() {
            self.closed.insert((owner.route, id));
        }
        self.revisions.clear();
        self.pipe = None;
    }
    pub(super) fn stop_transport(&mut self) {
        self.stop_all();
        self.closed.clear();
        self.lost.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Set CODUX_TEST_DESKTOP_PACKAGE to the freshly built tailremote folder"]
    fn provider_accepts_clean_packaged_host_without_starting_it() {
        let path = PathBuf::from(std::env::var_os("CODUX_TEST_DESKTOP_PACKAGE").unwrap());
        assert!(validate(&path).is_some());
    }

    #[test]
    fn provider_manifest_rejects_missing_modified_foreign_and_traversing_files() {
        let root = std::env::temp_dir().join(format!("codux-package-{}", Uuid::new_v4()));
        let path = root.join("provider");
        std::fs::create_dir_all(path.join("Web")).unwrap();
        let mut files = json!({});
        for file in [
            EXE,
            "Web/index.html",
            "Web/codux.js",
            "Web/source.zip",
            "LICENSE",
            "THIRD_PARTY_LICENSES.md",
        ] {
            std::fs::write(path.join(file), b"fixture").unwrap();
            files[file] = json!(format!("{:x}", Sha256::digest(b"fixture")));
        }
        let save = |files: &Value, revision: &str| {
            std::fs::write(path.join("manifest.json"), json!({
                "files": files, "protocol": 1, "upstream": revision, "patch": format!("{:x}", Sha256::digest(PATCH)),
            }).to_string()).unwrap();
        };
        save(&files, UPSTREAM);
        assert!(validate(&path).is_some());
        std::fs::write(path.join("Web/unlisted.js"), b"extra").unwrap();
        assert!(validate(&path).is_none());
        std::fs::remove_file(path.join("Web/unlisted.js")).unwrap();
        let mut invalid: Value =
            serde_json::from_slice(&std::fs::read(path.join("manifest.json")).unwrap()).unwrap();
        invalid["patch"] = json!("older");
        std::fs::write(path.join("manifest.json"), invalid.to_string()).unwrap();
        assert!(validate(&path).is_none());
        save(&files, "unrelated");
        assert!(validate(&path).is_none());
        std::fs::write(root.join("outside"), b"fixture").unwrap();
        let mut other = files.clone();
        other["../outside"] = files[EXE].clone();
        save(&other, UPSTREAM);
        assert!(validate(&path).is_none());
        save(&files, UPSTREAM);
        std::fs::write(path.join("Web/codux.js"), b"modified").unwrap();
        assert!(validate(&path).is_none());
        std::fs::write(path.join("Web/codux.js"), b"fixture").unwrap();
        std::fs::remove_file(path.join("Web/source.zip")).unwrap();
        assert!(validate(&path).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
