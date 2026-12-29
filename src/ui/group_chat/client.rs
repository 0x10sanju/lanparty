use ratatui::{Frame, layout::Rect};

use crate::{
    state::{group_chat::GroupChatClientState, ui::UiState},
    ui::group_chat::chat::draw_chat_view,
};

pub fn draw_client(
    frame: &mut Frame,
    inner: Rect,
    ui_state: &mut UiState,
    gc_client_state: &GroupChatClientState,
) {
    draw_chat_view(
        frame,
        inner,
        ui_state,
        &gc_client_state.messages,
        &gc_client_state.users,
        None,
    );
}
