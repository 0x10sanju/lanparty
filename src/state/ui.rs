use std::net::Ipv4Addr;
use std::time::Instant;

use color_eyre::eyre::Report;

use crate::{themes::Theme, ui::profile::username};

pub struct UiState {
    pub theme: Theme,
    pub username: String,

    pub in_home: bool,
    pub in_submenu: bool,
    pub in_chat: Option<InChat>,

    pub home_state: HomeOptions,

    pub home_hovered: Option<usize>,
    pub home_selected: Option<usize>,

    pub submenu_hovered: Option<usize>,
    pub submenu_selected: Option<usize>,

    pub error: Option<Report>,

    pub local_ip: Ipv4Addr,

    pub input_mode: Option<InputMode>,
    pub input: String,
    pub previous_text: String,

    pub gc_mode: Option<GroupChatMode>,

    pub dc_screen: DirectChatScreen,

    pub chat_scroll: u16,
    pub chat_max_scroll: u16,
    pub chat_at_bottom: bool,

    pub last_escape: Option<Instant>,
    pub chat_notice: Option<String>,
    pub group_chat_notice: Option<String>,
    pub ac_index: usize,
    pub ac_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeOptions {
    DirectChat,
    GroupChat,
    FileTransfer,
    Profile,
    Themes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    ChangeUsername,
    DirectChat,
    GroupChat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InChat {
    Direct,
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectChatScreen {
    Selector,
    Lan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupChatMode {
    Client,
    Host,
}

impl UiState {
    pub fn new() -> Self {
        Self {
            theme: Theme::Dark,
            username: username::default_username(),

            in_home: true,
            in_submenu: false,
            in_chat: None,

            home_state: HomeOptions::DirectChat,

            home_hovered: Some(0),
            home_selected: None,

            submenu_hovered: Some(0),
            submenu_selected: None,

            error: None,

            local_ip: Ipv4Addr::UNSPECIFIED,

            input: String::new(),
            input_mode: None,
            previous_text: String::new(),

            gc_mode: None,
            dc_screen: DirectChatScreen::Selector,

            chat_scroll: 0,
            chat_max_scroll: 0,
            chat_at_bottom: true,

            last_escape: None,
            chat_notice: None,
            group_chat_notice: None,
            ac_index: 0,
            ac_open: false,
        }
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self::new()
    }
}
