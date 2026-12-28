use std::net::Ipv4Addr;

pub struct DirectChatState {
    pub connected_user_ip: Option<Ipv4Addr>,
}

impl DirectChatState {
    pub fn new() -> Self {
        Self {
            connected_user_ip: None,
        }
    }
}

impl Default for DirectChatState {
    fn default() -> Self {
        Self::new()
    }
}
