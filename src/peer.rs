use crate::packet::Packet;

pub struct Peer {
    id: u64,
}

#[derive(Clone, Copy)]
pub struct PeerSend {
    id: u64,
}

#[derive(Clone, Copy)]
pub struct PeerRecv {
    id: u64,
}

impl PeerSend {
    pub fn send(&self, data: impl AsRef<[u8]>) {}
}

impl PeerRecv {
    pub fn recv(&self) -> Result<Option<Packet>, ()> {
        Err(())
    }
}

#[derive(Default)]
pub struct PeerBuilder {
    max_connections: Option<u32>,
    max_incoming_connections: Option<u32>,
}

impl Peer {
    pub fn builder() -> PeerBuilder {
        PeerBuilder::default()
    }
}

impl PeerBuilder {
    pub fn max_connections(mut self, connections: u32) -> Self {
        self.max_connections = Some(connections);
        self
    }

    pub fn max_incoming_connections(mut self, connections: u32) -> Self {
        self.max_incoming_connections = Some(connections);
        self
    }

    pub fn build(self) -> (PeerSend, PeerRecv) {
        (PeerSend { id: 0 }, PeerRecv { id: 0 })
    }
}
