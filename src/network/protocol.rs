use serde::{Deserialize, Serialize};

use crate::system::username::MAX_USERNAME_LEN;

pub const PORT: u16 = 55555;
pub const DISCOVERY_PACKET: &str = "lanparty";
pub const MAX_BEACON_PACKET_SIZE: usize = DISCOVERY_PACKET.len() + 1 + (MAX_USERNAME_LEN * 4);
pub const MAX_PACKET_SIZE: usize = 24 * 1024;

type UserID = u32;

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: UserID,
    pub username: String,
}

#[derive(Serialize, Deserialize)]
pub enum ClientPacket {
    Join { id: UserID, username: String },
    Message(String),
}

#[derive(Serialize, Deserialize)]
pub enum HostPacket {
    Welcome { your_id: u32 },
    UserList(Vec<User>),
    Message { from: UserID, text: String },
}
