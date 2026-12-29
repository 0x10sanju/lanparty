use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

use crate::ui::profile::username::MAX_USERNAME_LEN;

pub const PORT: u16 = 55555;
pub const DISCOVERY_PACKET: &str = "lanparty";
pub const MAX_BEACON_PACKET_SIZE: usize = DISCOVERY_PACKET.len() + 1 + (MAX_USERNAME_LEN * 4);
pub const MAX_PACKET_SIZE: usize = 24 * 1024;
pub const PROTOCOL_VERSION: u8 = 2;
pub const MAX_CHAT_MESSAGE_BYTES: usize = 4000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub ip: Ipv4Addr,
    pub username: String,
    pub online: bool,
}

#[derive(Serialize, Deserialize)]
pub enum ClientPacket {
    Join { version: u8, username: String },
    Message(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum HostPacket {
    UserList(Vec<User>),
    Message { from: Ipv4Addr, text: String },
    SystemNotice(String),
}

#[derive(Debug, Clone)]
pub enum HostOutgoing {
    Chat(String),
    Kick(Ipv4Addr),
    Mute(Ipv4Addr),
}
