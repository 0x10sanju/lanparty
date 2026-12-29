use lanparty::state::ui::UiState;

#[test]
fn default_state() {
    let s = UiState::new();
    assert!(s.in_home);
    assert!(!s.in_submenu);
    assert!(s.in_chat.is_none());
    assert_eq!(s.home_hovered, Some(0));
    assert_eq!(s.submenu_hovered, Some(0));
    assert!(s.chat_at_bottom);
    assert!(!s.ac_open);
    assert_eq!(s.ac_index, 0);
    assert!(s.chat_notice.is_none());
    assert!(s.last_escape.is_none());
}
