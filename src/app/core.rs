use crate::{
    network::session::Network,
    state::{
        group_chat::{GroupChatClientState, GroupChatHostState},
        ui::UiState,
    },
};

pub struct App {
    pub ui_state: UiState,
    pub gc_host_state: GroupChatHostState,
    pub gc_client_state: GroupChatClientState,
    pub network: Network,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let mut ui_state = UiState::new();
        let gc_host_state = GroupChatHostState::new();
        let gc_client_state = GroupChatClientState::new();

        let (network, netinfo) = Network::new();
        match netinfo {
            Ok(info) => ui_state.local_ip = info.local_ipv4,
            Err(err) => ui_state.error = Some(err),
        }

        Self {
            ui_state,
            gc_host_state,
            gc_client_state,
            network,
            should_quit: false,
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
