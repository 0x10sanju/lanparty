use std::{
    collections::{HashMap, HashSet},
    net::Ipv4Addr,
    time::Instant,
};

use crate::network::protocol::{HostPacket, User};

pub struct GroupChatHostState {
    pub users: Vec<User>,
    pub messages: Vec<ChatMessage>,
    pub muted_ips: HashSet<Ipv4Addr>,
}

impl GroupChatHostState {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            messages: Vec::new(),
            muted_ips: HashSet::new(),
        }
    }
}

impl Default for GroupChatHostState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct GroupChatClientState {
    pub users: Vec<User>,
    pub messages: Vec<ChatMessage>,
    pub discovered_hosts: HashMap<Ipv4Addr, String>,
    pub host_decided: bool,
    pub host_ip: Option<Ipv4Addr>,
    pub pending_join: Option<PendingJoin>,
    pub next_attempt: u64,
    pub active_attempt: Option<u64>,
}

impl GroupChatClientState {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            messages: Vec::new(),
            discovered_hosts: HashMap::new(),
            host_decided: false,
            host_ip: None,
            pending_join: None,
            next_attempt: 0,
            active_attempt: None,
        }
    }

    pub fn begin_join(&mut self, ip: Ipv4Addr) -> u64 {
        self.next_attempt = self.next_attempt.wrapping_add(1);
        if self.next_attempt == 0 {
            self.next_attempt = 1;
        }
        let attempt = self.next_attempt;
        self.active_attempt = Some(attempt);
        self.host_ip = Some(ip);
        self.host_decided = false;
        self.users.clear();
        self.messages.clear();
        self.pending_join = Some(PendingJoin {
            ip,
            attempt,
            started_at: Instant::now(),
            status: ConnectionStatus::Connecting,
        });
        attempt
    }

    pub fn cancel_join(&mut self) {
        self.pending_join = None;
        self.host_decided = false;
        self.host_ip = None;
        self.active_attempt = None;
        self.users.clear();
        self.messages.clear();
    }

    pub fn fail_join(&mut self, attempt: u64, message: String) -> bool {
        let Some(pending) = self.pending_join.as_mut() else {
            return false;
        };
        if pending.attempt != attempt || !matches!(pending.status, ConnectionStatus::Connecting) {
            return false;
        }
        pending.status = ConnectionStatus::Failed(message);
        self.active_attempt = None;
        self.users.clear();
        self.messages.clear();
        true
    }

    pub fn take_success(&mut self, attempt: u64) -> bool {
        let Some(pending) = self.pending_join.as_ref() else {
            return false;
        };
        if pending.attempt != attempt || !matches!(pending.status, ConnectionStatus::Connecting) {
            return false;
        }
        self.pending_join = None;
        self.host_decided = true;
        self.active_attempt = Some(attempt);
        true
    }

    pub fn connecting_attempt(&self) -> Option<u64> {
        self.pending_join
            .as_ref()
            .and_then(|p| matches!(p.status, ConnectionStatus::Connecting).then_some(p.attempt))
    }

    pub fn is_current_attempt(&self, attempt: u64) -> bool {
        self.active_attempt == Some(attempt)
    }
}

impl Default for GroupChatClientState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub struct ChatMessage {
    pub sender: Ipv4Addr,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingJoin {
    pub ip: Ipv4Addr,
    pub attempt: u64,
    pub started_at: Instant,
    pub status: ConnectionStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connecting,
    Failed(String),
}

pub fn apply_host_packet_to_client(state: &mut GroupChatClientState, packet: HostPacket) {
    match packet {
        HostPacket::UserList(users) => state.users = users,
        HostPacket::Message { from, text } => state.messages.push(ChatMessage {
            sender: from,
            message: text,
        }),
        HostPacket::SystemNotice(_) => {}
    }
}

pub fn apply_host_packet_to_host(state: &mut GroupChatHostState, packet: HostPacket) {
    match packet {
        HostPacket::UserList(users) => state.users = users,
        HostPacket::Message { from, text } => state.messages.push(ChatMessage {
            sender: from,
            message: text,
        }),
        HostPacket::SystemNotice(_) => {}
    }
}
