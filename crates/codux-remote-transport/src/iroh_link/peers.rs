//! Only authenticated peers participate in delivery, including broadcasts.
use super::*;

struct Binding {
    endpoint: String,
    device: String,
    senders: PeerSenders,
}

#[derive(Default)]
pub(super) struct AuthenticatedPeers {
    active: HashMap<u64, Binding>,
    closed: bool,
}

pub(super) enum Authenticated {
    Existing,
    New { replaced: Option<u64> },
}

impl AuthenticatedPeers {
    // Return None on a retired connection or identity change. An endpoint is
    // authenticated by iroh independently of the Codux device token.
    pub(super) fn bind(
        &mut self,
        endpoint: &str,
        device: &str,
        peer: &PeerSenders,
    ) -> Option<Authenticated> {
        if self.closed || device.trim().is_empty() || peer.closed.load(Ordering::SeqCst) {
            return None;
        }
        if let Some(active) = self.active.get(&peer.id) {
            return (active.endpoint == endpoint && active.device == device)
                .then_some(Authenticated::Existing);
        }
        let replaced = self
            .active
            .iter()
            .find_map(|(&id, b)| (b.endpoint == endpoint && b.device == device).then_some(id));
        if let Some(id) = replaced {
            if id > peer.id {
                peer.closed.store(true, Ordering::SeqCst);
                return None;
            }
            self.remove(id);
        }
        self.active.insert(
            peer.id,
            Binding {
                endpoint: endpoint.into(),
                device: device.into(),
                senders: peer.clone(),
            },
        );
        Some(Authenticated::New { replaced })
    }

    pub(super) fn remove(&mut self, id: u64) -> Option<(String, bool)> {
        let b = self.active.remove(&id)?;
        b.senders.closed.store(true, Ordering::SeqCst);
        let last = !self.active.values().any(|other| other.device == b.device);
        Some((b.device, last))
    }

    pub(super) fn get(&self, id: u64, device: &str) -> Option<&PeerSenders> {
        self.active
            .get(&id)
            .filter(|b| b.device == device && !b.senders.closed.load(Ordering::SeqCst))
            .map(|b| &b.senders)
    }

    pub(super) fn matching<'a>(
        &'a self,
        device: Option<&'a str>,
    ) -> impl Iterator<Item = &'a PeerSenders> {
        self.active
            .values()
            .filter(move |b| {
                device.is_none_or(|d| d == b.device) && !b.senders.closed.load(Ordering::SeqCst)
            })
            .map(|b| &b.senders)
    }

    pub(super) fn retire(&mut self, device: Option<&str>) -> Vec<(u64, String, bool)> {
        if device.is_none() {
            self.closed = true;
        }
        let ids = self
            .active
            .iter()
            .filter_map(|(&id, b)| device.is_none_or(|d| d == b.device).then_some(id))
            .collect::<Vec<_>>();
        ids.into_iter()
            .filter_map(|id| self.remove(id).map(|(d, last)| (id, d, last)))
            .collect()
    }
}
