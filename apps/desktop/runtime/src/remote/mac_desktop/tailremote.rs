//! The managed macOS provider lives inside the running Codux bundle. Nothing
//! in a remote request or saved desktop origin selects its executable.
use std::net::SocketAddrV4;

pub(crate) fn direct_address(origin: &str) -> Option<SocketAddrV4> {
    let address = origin
        .strip_prefix("http://")?
        .parse::<SocketAddrV4>()
        .ok()?;
    let ip = address.ip();
    ((ip.is_private() || ip.is_link_local())
        && address.port() >= 1024
        && origin == format!("http://{address}"))
    .then_some(address)
}

#[cfg(target_os = "macos")]
pub(crate) use bundle::command;
#[cfg(target_os = "macos")]
pub use bundle::{Permissions, installed, permissions};

#[cfg(target_os = "macos")]
mod bundle {
    use codux_protocol::desktop::INVALID_PACKAGE;
    use std::{
        path::{Path, PathBuf},
        process::{Command, Stdio},
    };

    const HELPER: &str = "Helpers/CoduxTailRemote.app";
    const BINARY: &str = "Contents/MacOS/CoduxTailRemote";

    fn contents() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        let macos = exe.parent()?;
        let contents = macos.parent()?;
        (macos.ends_with("MacOS")
            && contents.ends_with("Contents")
            && contents.parent()?.extension()? == "app")
            .then(|| contents.to_owned())
    }

    pub fn installed() -> bool {
        contents().is_some_and(|p| p.join(HELPER).exists())
    }

    fn signed(path: &Path, requirement: Option<&str>) -> bool {
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict"])
            .args(requirement)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|result| result.success())
    }

    pub(crate) fn command() -> Result<Command, &'static str> {
        let contents = contents().ok_or(INVALID_PACKAGE)?;
        let helper = contents.join(HELPER);
        let binary = helper.join(BINARY);
        // Check both the outer bundle's seal on the nested code and the
        // helper's own signature (including its viewer resources).
        if binary.canonicalize().ok().as_ref() != Some(&binary)
            || !signed(contents.parent().ok_or(INVALID_PACKAGE)?, None)
            || !signed(
                &helper,
                Some(r#"-R=identifier "com.duxweb.codux.tailremote""#),
            )
        {
            return Err(INVALID_PACKAGE);
        }
        let mut command = Command::new(binary);
        command.current_dir(helper).env_clear();
        Ok(command)
    }

    #[derive(Clone, Copy)]
    pub struct Permissions {
        pub screen: bool,
        pub control: bool,
    }

    /// Run off the UI thread. Only a local click supplies Some(input).
    pub fn permissions(request: Option<bool>) -> Option<Permissions> {
        let output = command()
            .ok()?
            .arg(match request {
                None => "--permissions",
                Some(false) => "--request-screen",
                Some(true) => "--request-control",
            })
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let line = std::str::from_utf8(&output.stdout).ok()?.trim();
        let (screen, control) = line.strip_prefix("permissions ")?.split_once(' ')?;
        (output.status.success() && matches!(screen, "0" | "1") && matches!(control, "0" | "1"))
            .then_some(Permissions {
                screen: screen == "1",
                control: control == "1",
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_mac_requires_a_canonical_private_endpoint() {
        for invalid in [
            "https://10.0.0.1:34012",
            "http://localhost:34012",
            "http://127.0.0.1:34012",
            "http://203.0.113.2:34012",
            "http://192.168.1.2:0",
            "http://192.168.1.2:80",
            "http://192.168.1.2:34012/",
            "http://192.168.1.2:34012/t/token",
            "http://192.168.1.2:34012?ticket=abc",
            "http://u:p@192.168.1.2:34012",
        ] {
            assert!(direct_address(invalid).is_none(), "{invalid}");
        }
        assert!(direct_address("http://192.168.1.20:49610").is_some());
        assert!(direct_address("http://169.254.1.20:49610").is_some());
    }
}
