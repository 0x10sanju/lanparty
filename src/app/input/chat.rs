use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::{
    app::core::App,
    state::ui::{GroupChatMode, InputMode},
};

fn filtered_commands(is_host: bool, input: &str) -> Vec<(&'static str, &'static str)> {
    let all: Vec<(&str, &str)> = if is_host {
        vec![
            ("/kick", "/kick <ipaddr> - Kick a client by IP"),
            ("/mute", "/mute <ipaddr> - Mute a client by IP"),
            ("/leave", "/leave - Leave the current group"),
            ("/quit", "/quit - Exit the application"),
            ("/exit", "/exit - Exit the application"),
        ]
    } else {
        vec![
            ("/leave", "/leave - Leave the current group"),
            ("/quit", "/quit - Exit the application"),
            ("/exit", "/exit - Exit the application"),
        ]
    };
    let q = input.to_lowercase();
    all.into_iter()
        .filter(|(name, _)| name.starts_with(&q))
        .collect()
}

impl App {
    pub fn handle_chat_key(&mut self, key_event: KeyEvent) {
        let Some(gc_mode) = self.ui_state.gc_mode else {
            return;
        };

        match gc_mode {
            GroupChatMode::Client if !self.gc_client_state.host_decided => {
                let pending_status = self
                    .gc_client_state
                    .pending_join
                    .as_ref()
                    .map(|p| p.status.clone());
                match pending_status {
                    Some(crate::state::group_chat::ConnectionStatus::Connecting) => {
                        if matches!(key_event.code, KeyCode::Esc) {
                            self.network.cancel_join();
                            self.gc_client_state.cancel_join();
                            self.ui_state.input.clear();
                            self.ui_state.input_mode = None;
                        }
                        // Ignore all other keys while connecting (Ctrl+C handled in main).
                    }
                    Some(crate::state::group_chat::ConnectionStatus::Failed(_)) => {
                        if matches!(key_event.code, KeyCode::Enter | KeyCode::Esc) {
                            self.gc_client_state.pending_join = None;
                            self.ui_state.input.clear();
                            self.ui_state.input_mode = None;
                        }
                        // Ignore all other keys while the failure popup is shown.
                    }
                    None => {
                        if let Some(InputMode::GroupChat) = self.ui_state.input_mode {
                            match key_event.code {
                                KeyCode::Char(c)
                                    if (c.is_ascii_digit() || c == '.')
                                        && self.ui_state.input.len() < 15 =>
                                {
                                    self.ui_state.input.push(c);
                                }
                                KeyCode::Backspace => {
                                    self.ui_state.input.pop();
                                }
                                KeyCode::Enter | KeyCode::Right => {
                                    if let Ok(ip) =
                                        self.ui_state.input.parse::<std::net::Ipv4Addr>()
                                    {
                                        self.ui_state.input.clear();
                                        self.ui_state.input_mode = None;
                                        self.gc_client_state.begin_join(ip);
                                    }
                                }
                                KeyCode::Esc => {
                                    self.ui_state.input.clear();
                                    self.ui_state.input_mode = None;
                                }
                                _ => {}
                            }
                        } else {
                            match key_event.code {
                                KeyCode::Enter => {
                                    self.ui_state.input = self
                                        .gc_client_state
                                        .discovered_hosts
                                        .keys()
                                        .next()
                                        .map(ToString::to_string)
                                        .unwrap_or_default();
                                    self.ui_state.input_mode = Some(InputMode::GroupChat);
                                }
                                KeyCode::Esc => {
                                    self.network.leave_group();
                                    self.ui_state.in_chat = None;
                                    self.ui_state.gc_mode = None;
                                    self.ui_state.in_home = false;
                                    self.ui_state.in_submenu = true;
                                    self.ui_state.home_state =
                                        crate::state::ui::HomeOptions::GroupChat;
                                    self.ui_state.submenu_hovered = Some(0);
                                    self.ui_state.submenu_selected = None;
                                    self.ui_state.input.clear();
                                    self.ui_state.input_mode = None;
                                    self.ui_state.chat_notice = None;
                                    self.gc_client_state =
                                        crate::state::group_chat::GroupChatClientState::new();
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            GroupChatMode::Client | GroupChatMode::Host => match key_event.code {
                KeyCode::Esc => {
                    if self.ui_state.ac_open {
                        self.ui_state.ac_open = false;
                        self.ui_state.last_escape = None;
                    } else {
                        let now = std::time::Instant::now();
                        let double = self
                            .ui_state
                            .last_escape
                            .map(|t| now.duration_since(t).as_millis() < 500)
                            .unwrap_or(false);
                        if double {
                            self.network.leave_group();
                            self.ui_state.in_chat = None;
                            self.ui_state.gc_mode = None;
                            self.ui_state.in_home = true;
                            self.ui_state.in_submenu = false;
                            self.ui_state.last_escape = None;
                            self.ui_state.chat_scroll = 0;
                            self.ui_state.chat_max_scroll = 0;
                            self.ui_state.chat_at_bottom = true;
                            self.ui_state.input.clear();
                            self.ui_state.ac_open = false;
                            self.ui_state.ac_index = 0;
                            self.ui_state.chat_notice = None;
                            self.gc_host_state =
                                crate::state::group_chat::GroupChatHostState::new();
                            self.gc_client_state =
                                crate::state::group_chat::GroupChatClientState::new();
                        } else {
                            self.ui_state.last_escape = Some(now);
                        }
                    }
                }
                KeyCode::Char(c) => {
                    if self.ui_state.input.len() + c.len_utf8()
                        <= crate::network::protocol::MAX_CHAT_MESSAGE_BYTES
                    {
                        self.ui_state.input.push(c);
                    }
                    self.ui_state.ac_open =
                        self.ui_state.input.starts_with('/') && !self.ui_state.input.contains(' ');
                    if self.ui_state.ac_open {
                        self.ui_state.ac_index = 0;
                    }
                    self.ui_state.chat_notice = None;
                }
                KeyCode::Backspace => {
                    self.ui_state.input.pop();
                    self.ui_state.ac_open =
                        self.ui_state.input.starts_with('/') && !self.ui_state.input.contains(' ');
                    if self.ui_state.ac_open {
                        self.ui_state.ac_index = 0;
                    }
                }
                KeyCode::Enter => {
                    if self.ui_state.ac_open {
                        let is_host = gc_mode == GroupChatMode::Host;
                        let sugg = filtered_commands(is_host, &self.ui_state.input);
                        if let Some((name, _)) = sugg.get(self.ui_state.ac_index) {
                            self.ui_state.input = (*name).to_string();
                            if *name == "/kick" || *name == "/mute" {
                                self.ui_state.input.push(' ');
                            }
                        }
                        self.ui_state.ac_open = false;
                        self.ui_state.last_escape = None;
                    } else if !self.ui_state.input.is_empty() {
                        let msg = std::mem::take(&mut self.ui_state.input);
                        if msg.starts_with('/') {
                            let parts: Vec<&str> = msg.split_whitespace().collect();
                            match parts.as_slice() {
                                ["/quit"] | ["/exit"] => {
                                    self.should_quit = true;
                                }
                                ["/leave"] => {
                                    self.network.leave_group();
                                    self.ui_state.in_chat = None;
                                    self.ui_state.gc_mode = None;
                                    self.ui_state.in_home = true;
                                    self.ui_state.in_submenu = false;
                                    self.ui_state.chat_scroll = 0;
                                    self.ui_state.chat_max_scroll = 0;
                                    self.ui_state.chat_at_bottom = true;
                                    self.ui_state.chat_notice = None;
                                    self.gc_host_state =
                                        crate::state::group_chat::GroupChatHostState::new();
                                    self.gc_client_state =
                                        crate::state::group_chat::GroupChatClientState::new();
                                }
                                ["/kick", ip] if gc_mode == GroupChatMode::Host => {
                                    if let Ok(addr) = ip.parse::<std::net::Ipv4Addr>() {
                                        if addr == self.ui_state.local_ip {
                                            self.ui_state.chat_notice =
                                                Some("Cannot kick host".into());
                                        } else if !self
                                            .gc_host_state
                                            .users
                                            .iter()
                                            .any(|u| u.ip == addr)
                                        {
                                            self.ui_state.chat_notice =
                                                Some(format!("User not found: {addr}"));
                                        } else if self.network.kick(addr) {
                                            self.ui_state.chat_notice =
                                                Some(format!("Kicked {addr}"));
                                        } else {
                                            self.ui_state.chat_notice = Some("Kick failed".into());
                                        }
                                    } else {
                                        self.ui_state.chat_notice =
                                            Some("Usage: /kick <ipaddr>".into());
                                    }
                                }
                                ["/mute", ip] if gc_mode == GroupChatMode::Host => {
                                    if let Ok(addr) = ip.parse::<std::net::Ipv4Addr>() {
                                        if addr == self.ui_state.local_ip {
                                            self.ui_state.chat_notice =
                                                Some("Cannot mute host".into());
                                        } else if !self
                                            .gc_host_state
                                            .users
                                            .iter()
                                            .any(|u| u.ip == addr)
                                        {
                                            self.ui_state.chat_notice =
                                                Some(format!("User not found: {addr}"));
                                        } else if !self.network.mute(addr) {
                                            self.ui_state.chat_notice = Some("Mute failed".into());
                                        }
                                    } else {
                                        self.ui_state.chat_notice =
                                            Some("Usage: /mute <ipaddr>".into());
                                    }
                                }
                                ["/kick"] if gc_mode == GroupChatMode::Host => {
                                    self.ui_state.chat_notice =
                                        Some("Usage: /kick <ipaddr>".into());
                                }
                                ["/mute"] if gc_mode == GroupChatMode::Host => {
                                    self.ui_state.chat_notice =
                                        Some("Usage: /mute <ipaddr>".into());
                                }
                                ["/kick", ..] | ["/mute", ..] => {
                                    self.ui_state.chat_notice = Some("Host-only command".into());
                                }
                                _ => {
                                    self.ui_state.chat_notice = Some("Unknown command".into());
                                }
                            }
                        } else {
                            let sent = match gc_mode {
                                GroupChatMode::Client => self.network.send_client_message(msg),
                                GroupChatMode::Host => self.network.send_host_message(msg),
                            };
                            if sent {
                                self.ui_state.chat_at_bottom = true;
                                self.ui_state.chat_scroll = self.ui_state.chat_max_scroll;
                            }
                        }
                    }
                }
                KeyCode::Up => {
                    if self.ui_state.ac_open {
                        let is_host = gc_mode == GroupChatMode::Host;
                        let sugg = filtered_commands(is_host, &self.ui_state.input);
                        if !sugg.is_empty() {
                            self.ui_state.ac_index = self.ui_state.ac_index.saturating_sub(1);
                        }
                    } else {
                        self.ui_state.chat_at_bottom = false;
                        self.ui_state.chat_scroll = self.ui_state.chat_scroll.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if self.ui_state.ac_open {
                        let is_host = gc_mode == GroupChatMode::Host;
                        let sugg = filtered_commands(is_host, &self.ui_state.input);
                        if !sugg.is_empty() {
                            self.ui_state.ac_index =
                                (self.ui_state.ac_index + 1).min(sugg.len() - 1);
                        }
                    } else {
                        self.ui_state.chat_scroll = self
                            .ui_state
                            .chat_scroll
                            .saturating_add(1)
                            .min(self.ui_state.chat_max_scroll);
                        if self.ui_state.chat_scroll == self.ui_state.chat_max_scroll {
                            self.ui_state.chat_at_bottom = true;
                        }
                    }
                }
                KeyCode::Tab if self.ui_state.ac_open => {
                    let is_host = gc_mode == GroupChatMode::Host;
                    let sugg = filtered_commands(is_host, &self.ui_state.input);
                    if let Some((name, _)) = sugg.get(self.ui_state.ac_index) {
                        self.ui_state.input = (*name).to_string();
                        if *name == "/kick" || *name == "/mute" {
                            self.ui_state.input.push(' ');
                        }
                    }
                    self.ui_state.ac_open = false;
                    self.ui_state.last_escape = None;
                }
                _ => {}
            },
        }
    }
}
