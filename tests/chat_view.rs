use lanparty::network::protocol::User;
use lanparty::state::{
    group_chat::ChatMessage,
    ui::{GroupChatMode, UiState},
};
use lanparty::ui::group_chat::chat::draw_chat_view;
use ratatui::{Terminal, backend::TestBackend};
use std::net::Ipv4Addr;

#[test]
fn renders_users_and_messages() {
    let backend = TestBackend::new(90, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut ui = UiState::new();
    ui.gc_mode = Some(GroupChatMode::Host);

    let messages = vec![ChatMessage {
        sender: Ipv4Addr::new(192, 168, 1, 10),
        message: "hello".into(),
    }];
    let users = vec![
        User {
            ip: Ipv4Addr::new(192, 168, 1, 10),
            username: "host".into(),
            online: true,
        },
        User {
            ip: Ipv4Addr::new(192, 168, 1, 11),
            username: "guest".into(),
            online: false,
        },
    ];

    terminal
        .draw(|f| draw_chat_view(f, f.area(), &mut ui, &messages, &users, None))
        .unwrap();

    let buf = terminal.backend().buffer().clone();
    let mut all = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            all.push_str(buf[(x, y)].symbol());
        }
        all.push('\n');
    }

    assert!(all.contains("Users"));
    assert!(all.contains("Messages"));
    assert!(all.contains("host"));
    assert!(all.contains("guest"));
    assert!(all.contains("192.168.1.10"));
    assert!(all.contains("192.168.1.11"));
    assert!(all.contains("hello"));
}
