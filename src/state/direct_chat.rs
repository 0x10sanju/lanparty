use std::net::Ipv4Addr;

// Placeholder state for direct chat
#[allow(dead_code)]
pub struct DirectChatState {
    pub connected_user_ip: Option<Ipv4Addr>,
}

impl DirectChatState {
    #[allow(dead_code)]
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
