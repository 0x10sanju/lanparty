use std::{collections::HashMap, net::Ipv4Addr};

use crate::network::protocol::{HostPacket, User};

pub struct GroupChatHostState {
    pub users: Vec<User>,
    pub messages: Vec<ChatMessage>,
    pub ran_once: bool,
}

impl GroupChatHostState {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            messages: Vec::new(),
            ran_once: false,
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
    pub ran_once: bool,
    pub connected: bool,
}

impl GroupChatClientState {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            messages: Vec::new(),
            discovered_hosts: HashMap::new(),
            host_decided: false,
            host_ip: None,
            ran_once: false,
            connected: false,
        }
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

pub fn apply_host_packet_to_client(state: &mut GroupChatClientState, packet: HostPacket) {
    match packet {
        HostPacket::UserList(users) => state.users = users,
        HostPacket::Message { from, text } => state.messages.push(ChatMessage {
            sender: from,
            message: text,
        }),
    }
}

pub fn apply_host_packet_to_host(state: &mut GroupChatHostState, packet: HostPacket) {
    match packet {
        HostPacket::UserList(users) => state.users = users,
        HostPacket::Message { from, text } => state.messages.push(ChatMessage {
            sender: from,
            message: text,
        }),
    }
}
