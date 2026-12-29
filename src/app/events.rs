use crate::{
    app::core::App,
    network::{group_chat::HostEvent, session::ClientJoinEvent},
    state::group_chat::{apply_host_packet_to_client, apply_host_packet_to_host},
};

impl App {
    fn leave_group_to_menu(&mut self, notice: String) {
        self.network.leave_group();
        self.ui_state.in_chat = None;
        self.ui_state.gc_mode = None;
        self.ui_state.in_home = false;
        self.ui_state.in_submenu = true;
        self.ui_state.home_state = crate::state::ui::HomeOptions::GroupChat;
        self.ui_state.submenu_hovered = Some(0);
        self.ui_state.submenu_selected = None;
        self.ui_state.input.clear();
        self.ui_state.input_mode = None;
        self.ui_state.chat_notice = None;
        self.ui_state.group_chat_notice = Some(notice);
        self.ui_state.chat_scroll = 0;
        self.ui_state.chat_max_scroll = 0;
        self.ui_state.chat_at_bottom = true;
        self.ui_state.last_escape = None;
        self.ui_state.ac_open = false;
        self.ui_state.ac_index = 0;
        self.gc_host_state = crate::state::group_chat::GroupChatHostState::new();
        self.gc_client_state = crate::state::group_chat::GroupChatClientState::new();
    }

    pub fn drain_events(&mut self) {
        let events = self.network.drain();
        for discovered in events.discovered {
            self.gc_client_state
                .discovered_hosts
                .insert(discovered.ip, discovered.hostname);
        }
        for err_msg in events.errors {
            self.ui_state.error = Some(color_eyre::eyre::eyre!(err_msg));
        }

        let active = self.gc_client_state.active_attempt;
        let kicked = events.client_packets.iter().any(|p| {
            matches!(p, crate::network::protocol::HostPacket::SystemNotice(t) if t == "You were kicked")
        }) || self.ui_state.chat_notice.as_deref() == Some("You were kicked");
        let host_left_notice = events.client_packets.iter().any(|p| {
            matches!(p, crate::network::protocol::HostPacket::SystemNotice(t) if t == "Host left the chat")
        }) || self.ui_state.chat_notice.as_deref() == Some("Host left the chat");

        for event in events.host_events {
            match event {
                HostEvent::Packet(packet) => {
                    apply_host_packet_to_host(&mut self.gc_host_state, packet)
                }
                HostEvent::MuteState { ip, muted } => {
                    if muted {
                        self.gc_host_state.muted_ips.insert(ip);
                        self.ui_state.chat_notice = Some(format!("Muted {ip}"));
                    } else {
                        self.gc_host_state.muted_ips.remove(&ip);
                        self.ui_state.chat_notice = Some(format!("Unmuted {ip}"));
                    }
                }
            }
        }
        let mut disconnect_notice: Option<String> = None;
        for packet in events.client_packets {
            if let Some(attempt) = active
                && self.gc_client_state.is_current_attempt(attempt)
            {
                if let crate::network::protocol::HostPacket::SystemNotice(text) = &packet {
                    self.ui_state.chat_notice = Some(text.clone());
                    if text == "You were kicked" {
                        disconnect_notice = Some("You were kicked".to_string());
                    } else if text == "Host left the chat" {
                        disconnect_notice = Some("Host left the chat".to_string());
                    }
                }
                apply_host_packet_to_client(&mut self.gc_client_state, packet);
            }
        }

        if let Some(notice) = disconnect_notice
            && self.gc_client_state.host_decided
        {
            self.leave_group_to_menu(notice);
            return;
        }

        for join in events.client_join_events {
            match join {
                ClientJoinEvent::Connected(info) => {
                    if self.gc_client_state.take_success(info.attempt) {
                        self.network.finish_join();
                    }
                }
                ClientJoinEvent::Failed { attempt, message } => {
                    let was_connecting =
                        self.gc_client_state.pending_join.as_ref().is_some_and(|p| {
                            p.attempt == attempt.attempt
                                && matches!(
                                    p.status,
                                    crate::state::group_chat::ConnectionStatus::Connecting
                                )
                        });
                    let mapped = if message.contains("Host closed the chat") {
                        if let Some(ip) = self
                            .gc_client_state
                            .pending_join
                            .as_ref()
                            .and_then(|p| (p.attempt == attempt.attempt).then_some(p.ip))
                        {
                            format!("Couldn't reach {ip}")
                        } else {
                            "Couldn't reach host".to_string()
                        }
                    } else {
                        message.clone()
                    };

                    if was_connecting {
                        if self.gc_client_state.fail_join(attempt.attempt, mapped) {
                            self.network.cancel_join();
                        }
                    } else if self.gc_client_state.is_current_attempt(attempt.attempt)
                        && self.gc_client_state.host_decided
                    {
                        let notice = if kicked || message.contains("You were kicked") {
                            "You were kicked".to_string()
                        } else if host_left_notice || message.contains("Host left the chat") {
                            "Host left the chat".to_string()
                        } else {
                            "Disconnected from the chat".to_string()
                        };
                        self.leave_group_to_menu(notice);
                    }
                }
            }
        }
    }
}
