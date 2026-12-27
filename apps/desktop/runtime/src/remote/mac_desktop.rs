//! The built-in LAN media link exchanges ephemeral public keys over the
//! authenticated workspace. Packaged Macs also support managed TailRemote.
use codux_protocol::desktop::DesktopLaunch;
use iroh::{
    Endpoint, EndpointAddr, EndpointId, RelayMode, SecretKey,
    endpoint::{Connection, presets},
};
use std::net::{Ipv4Addr, SocketAddrV4};
use tokio::sync::OnceCell;

#[cfg(target_os = "macos")]
mod native;
#[cfg(any(target_os = "macos", feature = "smoke-loopback"))]
pub(crate) mod server;
pub mod tailremote;
#[cfg(target_os = "macos")]
pub use native::{permission_granted, request_permission};

#[cfg(target_os = "macos")]
pub(crate) fn lan_addresses() -> Vec<Ipv4Addr> {
    let mut interfaces = netdev::get_interfaces();
    interfaces.sort_by_key(|i| (!i.name.starts_with("en"), !i.default));
    let mut addresses = interfaces
        .into_iter()
        .filter(|i| i.is_up() && !i.is_loopback())
        .flat_map(|i| i.ipv4)
        .map(|n| n.addr())
        .filter(|ip| ip.is_private() || ip.is_link_local())
        .collect::<Vec<_>>();
    // An unplugged or unconfigured Ethernet interface on a Mac mini can
    // retain a link-local address while Wi-Fi has a usable private address.
    addresses.sort_by_key(Ipv4Addr::is_link_local);
    addresses
}

const ALPN: &[u8] = b"/codux/mac-desktop/1";

async fn endpoint(ip: Ipv4Addr, key: SecretKey) -> Option<Endpoint> {
    Endpoint::builder(presets::Minimal)
        .secret_key(key)
        .alpns(vec![ALPN.to_vec()])
        .relay_mode(RelayMode::Disabled)
        .portmapper_config(iroh::endpoint::PortmapperConfig::Disabled)
        .net_report_config(iroh::endpoint::NetReportConfig::minimal())
        .clear_address_lookup()
        .clear_ip_transports()
        .bind_addr((ip, 0))
        .ok()?
        .bind()
        .await
        .ok()
}

fn address(origin: &str) -> Option<SocketAddrV4> {
    let addr: SocketAddrV4 = origin.strip_prefix("quic://")?.parse().ok()?;
    let ip = addr.ip();
    (addr.port() != 0
        && (ip.is_private()
            || ip.is_link_local()
            || (cfg!(feature = "smoke-loopback") && ip.is_loopback())))
    .then_some(addr)
}

pub(crate) struct ClientKey(SecretKey);
impl ClientKey {
    pub(crate) fn new() -> Self {
        Self(SecretKey::generate())
    }
    pub(crate) fn id(&self) -> String {
        self.0.public().to_string()
    }

    pub(crate) fn viewer(self, launch: &DesktopLaunch) -> Option<Viewer> {
        let addr = address(&launch.origin)?;
        let host: EndpointId = launch.ticket.as_deref()?.parse().ok()?;
        Some(Viewer {
            key: self.0,
            host,
            addr,
            link: OnceCell::new(),
        })
    }
}

/// Owned by one private, local-code-only WebView. No secret reaches JavaScript.
pub struct Viewer {
    key: SecretKey,
    host: EndpointId,
    addr: SocketAddrV4,
    link: OnceCell<(Endpoint, Connection)>,
}

impl Viewer {
    pub fn address(&self) -> String {
        self.addr.ip().to_string()
    }

    pub async fn request(&self, bytes: &[u8]) -> Option<Vec<u8>> {
        let (_, connection) = self
            .link
            .get_or_try_init(|| async {
                let local = if self.addr.ip().is_loopback() {
                    Ipv4Addr::LOCALHOST
                } else {
                    Ipv4Addr::UNSPECIFIED
                };
                let endpoint = endpoint(local, self.key.clone()).await.ok_or(())?;
                let remote = EndpointAddr::new(self.host).with_ip_addr(self.addr.into());
                let connection = endpoint.connect(remote, ALPN).await.map_err(|_| ())?;
                Ok::<_, ()>((endpoint, connection))
            })
            .await
            .ok()?;
        let (mut send, mut recv) = connection.open_bi().await.ok()?;
        send.write_all(bytes).await.ok()?;
        send.finish().ok()?;
        // An empty frame reply reports capture failure, distinct from a broken
        // transport. Never accept an empty FIN as an input acknowledgement.
        recv.read_to_end(usize::MAX)
            .await
            .ok()
            .filter(|data| !data.is_empty() || (bytes.len() == 9 && bytes[0] == b'f'))
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        if let Some((_, connection)) = self.link.get() {
            connection.close(0u32.into(), b"viewer closed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_direct_lan_addresses() {
        assert!(address("quic://192.168.0.2:24151").is_some());
        for s in [
            "quic://8.8.8.8:123",
            "quic://10.1.0.2:0",
            "https://10.1.0.2:443",
            "quic://evil.example:443",
        ] {
            assert!(address(s).is_none());
        }
    }
}
