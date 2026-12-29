use std::time::Duration;

use crate::{
    app::core::App,
    state::ui::{GroupChatMode, InChat},
};

const JOIN_TIMEOUT: Duration = Duration::from_secs(5);

impl App {
    pub fn tick_sessions(&mut self) {
        if self.ui_state.error.is_none()
            && self.ui_state.in_chat == Some(InChat::Group)
            && let Some(gc_mode) = self.ui_state.gc_mode
        {
            match gc_mode {
                GroupChatMode::Host => self.network.start_host(&self.ui_state.username),
                GroupChatMode::Client => {
                    self.network.start_discovery();
                    if let Some(pending) = self.gc_client_state.pending_join.clone()
                        && matches!(
                            pending.status,
                            crate::state::group_chat::ConnectionStatus::Connecting
                        )
                    {
                        if pending.started_at.elapsed() >= JOIN_TIMEOUT {
                            let message = format!("Couldn't reach {}", pending.ip);
                            self.gc_client_state.fail_join(pending.attempt, message);
                            self.network.cancel_join();
                        } else {
                            self.network.join_host(
                                pending.ip,
                                &self.ui_state.username,
                                pending.attempt,
                            );
                        }
                    }
                }
            }
        }
    }
}
