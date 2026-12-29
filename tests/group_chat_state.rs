use lanparty::network::protocol::{HostPacket, User};
use lanparty::state::group_chat::{
    GroupChatClientState, GroupChatHostState, apply_host_packet_to_client,
    apply_host_packet_to_host,
};
use std::net::Ipv4Addr;

#[test]
fn apply_packets_updates_state() {
    let mut host = GroupChatHostState::new();
    let mut client = GroupChatClientState::new();
    let users = vec![User {
        ip: Ipv4Addr::new(1, 2, 3, 4),
        username: "u".into(),
        online: true,
    }];

    apply_host_packet_to_host(&mut host, HostPacket::UserList(users.clone()));
    apply_host_packet_to_client(&mut client, HostPacket::UserList(users));
    assert_eq!(host.users.len(), 1);
    assert_eq!(client.users.len(), 1);

    apply_host_packet_to_host(
        &mut host,
        HostPacket::Message {
            from: Ipv4Addr::new(1, 2, 3, 4),
            text: "hi".into(),
        },
    );
    apply_host_packet_to_client(
        &mut client,
        HostPacket::Message {
            from: Ipv4Addr::new(1, 2, 3, 4),
            text: "yo".into(),
        },
    );
    assert_eq!(host.messages[0].message, "hi");
    assert_eq!(client.messages[0].message, "yo");
}
