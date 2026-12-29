use ratatui::{Frame, layout::Rect};

use crate::{
    state::{group_chat::GroupChatHostState, ui::UiState},
    ui::group_chat::chat::draw_chat_view,
};

pub fn draw_host(
    frame: &mut Frame,
    inner: Rect,
    ui_state: &mut UiState,
    gc_host_state: &GroupChatHostState,
) {
    draw_chat_view(
        frame,
        inner,
        ui_state,
        &gc_host_state.messages,
        &gc_host_state.users,
        Some(&gc_host_state.muted_ips),
    );
}
