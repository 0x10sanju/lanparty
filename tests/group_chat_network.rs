use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use lanparty::network::group_chat::{self, HostEvent};
use lanparty::network::protocol::{HostOutgoing, HostPacket, MAX_CHAT_MESSAGE_BYTES};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::time::timeout;

const T: Duration = Duration::from_secs(2);

async fn recv_host_event(rx: &mut mpsc::Receiver<HostEvent>) -> HostEvent {
    timeout(T, rx.recv())
        .await
        .expect("timeout waiting for host event")
        .expect("host event channel closed")
}

async fn recv_client_packet(rx: &mut mpsc::Receiver<HostPacket>) -> HostPacket {
    timeout(T, rx.recv())
        .await
        .expect("timeout waiting for client packet")
        .expect("client packet channel closed")
}

async fn setup_host() -> (
    SocketAddr,
    mpsc::Sender<HostOutgoing>,
    mpsc::Receiver<HostEvent>,
    tokio::task::JoinHandle<()>,
) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind listener");
    let addr = listener.local_addr().expect("local addr");
    let (events_tx, events_rx) = mpsc::channel(64);
    let (outgoing_tx, outgoing_rx) = mpsc::channel(64);
    let host_ip = Ipv4Addr::new(10, 0, 0, 1);
    let handle = tokio::spawn(async move {
        let _ = group_chat::host(
            listener,
            host_ip,
            "host".to_string(),
            events_tx,
            outgoing_rx,
        )
        .await;
    });

    // host emits initial user list
    // drain happens in tests as needed
    (addr, outgoing_tx, events_rx, handle)
}

async fn connect_client(
    addr: SocketAddr,
    name: &str,
) -> (
    mpsc::Sender<String>,
    mpsc::Receiver<HostPacket>,
    tokio::task::JoinHandle<()>,
) {
    let (tx, rx) = mpsc::channel(64);
    let (out_tx, out_rx) = mpsc::channel(64);
    let connection = timeout(T, group_chat::connect(addr, name.to_string(), tx.clone()))
        .await
        .expect("connect timeout")
        .expect("connect failed");
    let handle = tokio::spawn(async move {
        let _ = group_chat::run_client(connection, tx, out_rx).await;
    });
    (out_tx, rx, handle)
}

async fn drain_until_user_count(
    rx: &mut mpsc::Receiver<HostEvent>,
    expected: usize,
) -> Vec<lanparty::network::protocol::User> {
    loop {
        let ev = recv_host_event(rx).await;
        if let HostEvent::Packet(HostPacket::UserList(users)) = ev
            && users.len() == expected
        {
            return users;
        }
    }
}

async fn drain_client_until_user_count(
    rx: &mut mpsc::Receiver<HostPacket>,
    expected: usize,
) -> Vec<lanparty::network::protocol::User> {
    loop {
        let pkt = recv_client_packet(rx).await;
        if let HostPacket::UserList(users) = pkt
            && users.len() == expected
        {
            return users;
        }
    }
}

#[tokio::test]
async fn mute_blocks_messages_unmute_restores_and_reconnect_stays_muted() {
    let (addr, host_out, mut host_rx, _host_handle) = setup_host().await;
    // initial host user list
    let _ = drain_until_user_count(&mut host_rx, 1).await;

    let (client_out, mut client_rx, client_handle) = connect_client(addr, "alice").await;
    let _ = drain_until_user_count(&mut host_rx, 2).await;
    let users = drain_client_until_user_count(&mut client_rx, 2).await;
    let alice_ip = users
        .iter()
        .find(|u| u.username == "alice")
        .expect("alice present")
        .ip;

    // baseline message goes through
    timeout(T, client_out.send("hello".to_string()))
        .await
        .expect("send hello timeout")
        .expect("send hello");
    loop {
        match recv_host_event(&mut host_rx).await {
            HostEvent::Packet(HostPacket::Message { from, text }) => {
                assert_eq!(from, alice_ip);
                assert_eq!(text, "hello");
                break;
            }
            HostEvent::Packet(HostPacket::UserList(_)) | HostEvent::MuteState { .. } => {}
            _ => {}
        }
    }

    // mute alice
    timeout(T, host_out.send(HostOutgoing::Mute(alice_ip)))
        .await
        .expect("send mute timeout")
        .expect("send mute");
    let mut saw_muted_notice = false;
    let mut saw_mute_state = false;
    for _ in 0..10 {
        if saw_muted_notice && saw_mute_state {
            break;
        }
        tokio::select! {
            pkt = timeout(T, client_rx.recv()) => {
                let pkt = pkt.expect("timeout").expect("client closed");
                if let HostPacket::SystemNotice(msg) = pkt {
                    assert_eq!(msg, "You were muted");
                    saw_muted_notice = true;
                }
            }
            ev = timeout(T, host_rx.recv()) => {
                let ev = ev.expect("timeout").expect("host closed");
                if let HostEvent::MuteState { ip, muted } = ev {
                    assert_eq!(ip, alice_ip);
                    assert!(muted);
                    saw_mute_state = true;
                }
            }
        }
    }
    assert!(saw_muted_notice, "muted notice not received");
    assert!(saw_mute_state, "mute state not received");

    // muted message must not reach host
    timeout(T, client_out.send("secret".to_string()))
        .await
        .expect("send secret timeout")
        .expect("send secret");
    let res = timeout(Duration::from_millis(300), host_rx.recv()).await;
    match res {
        Err(_) => {}
        Ok(Some(HostEvent::MuteState { .. })) => {}
        Ok(Some(HostEvent::Packet(HostPacket::UserList(_)))) => {}
        Ok(Some(HostEvent::Packet(HostPacket::Message { text, .. }))) => {
            panic!("muted message was forwarded: {text}");
        }
        Ok(Some(_)) => {}
        Ok(None) => {}
    }

    // unmute
    timeout(T, host_out.send(HostOutgoing::Mute(alice_ip)))
        .await
        .expect("send unmute timeout")
        .expect("send unmute");
    let mut saw_unmuted_notice = false;
    let mut saw_unmute_state = false;
    for _ in 0..10 {
        if saw_unmuted_notice && saw_unmute_state {
            break;
        }
        tokio::select! {
            pkt = timeout(T, client_rx.recv()) => {
                let pkt = pkt.expect("timeout").expect("client closed");
                if let HostPacket::SystemNotice(msg) = pkt {
                    assert_eq!(msg, "You were unmuted");
                    saw_unmuted_notice = true;
                }
            }
            ev = timeout(T, host_rx.recv()) => {
                let ev = ev.expect("timeout").expect("host closed");
                if let HostEvent::MuteState { ip, muted } = ev {
                    assert_eq!(ip, alice_ip);
                    assert!(!muted);
                    saw_unmute_state = true;
                }
            }
        }
    }
    assert!(saw_unmuted_notice, "unmuted notice not received");
    assert!(saw_unmute_state, "unmute state not received");

    timeout(T, client_out.send("after-unmute".to_string()))
        .await
        .expect("send after unmute timeout")
        .expect("send after unmute");
    loop {
        match recv_host_event(&mut host_rx).await {
            HostEvent::Packet(HostPacket::Message { text, .. }) => {
                assert_eq!(text, "after-unmute");
                break;
            }
            HostEvent::Packet(HostPacket::UserList(_)) | HostEvent::MuteState { .. } => {}
            _ => {}
        }
    }

    // mute again, then reconnect same IP and ensure still muted
    timeout(T, host_out.send(HostOutgoing::Mute(alice_ip)))
        .await
        .expect("send mute again timeout")
        .expect("send mute again");
    loop {
        match recv_host_event(&mut host_rx).await {
            HostEvent::MuteState { muted: true, .. } => break,
            HostEvent::Packet(HostPacket::UserList(_)) => {}
            _ => {}
        }
    }
    // drain client notice
    loop {
        let pkt = recv_client_packet(&mut client_rx).await;
        if let HostPacket::SystemNotice(msg) = pkt {
            assert_eq!(msg, "You were muted");
            break;
        }
    }

    drop(client_out);
    client_handle.abort();
    // wait for host to observe disconnect
    loop {
        if let HostEvent::Packet(HostPacket::UserList(users)) = recv_host_event(&mut host_rx).await
            && users.iter().any(|u| u.username == "alice" && !u.online)
        {
            break;
        }
    }

    let (client2_out, mut client2_rx, _client2_handle) = connect_client(addr, "alice").await;
    let _ = drain_until_user_count(&mut host_rx, 2).await;
    let _ = drain_client_until_user_count(&mut client2_rx, 2).await;

    timeout(T, client2_out.send("still-muted".to_string()))
        .await
        .expect("send still muted timeout")
        .expect("send still muted");
    let res = timeout(Duration::from_millis(300), host_rx.recv()).await;
    match res {
        Err(_) => {}
        Ok(Some(HostEvent::MuteState { .. })) => {}
        Ok(Some(HostEvent::Packet(HostPacket::UserList(_)))) => {}
        Ok(Some(HostEvent::Packet(HostPacket::Message { text, .. }))) => {
            panic!("muted message after reconnect was forwarded: {text}");
        }
        Ok(Some(_)) => {}
        Ok(None) => {}
    }
}

#[tokio::test]
async fn kick_sends_notice_to_kicked_client() {
    let (addr, host_out, mut host_rx, _host_handle) = setup_host().await;
    let _ = drain_until_user_count(&mut host_rx, 1).await;

    let (_client_out, mut client_rx, _client_handle) = connect_client(addr, "bob").await;
    let _ = drain_until_user_count(&mut host_rx, 2).await;
    let users = drain_client_until_user_count(&mut client_rx, 2).await;
    let bob_ip = users.iter().find(|u| u.username == "bob").unwrap().ip;

    timeout(T, host_out.send(HostOutgoing::Kick(bob_ip)))
        .await
        .expect("kick timeout")
        .expect("kick");

    let mut saw_kick = false;
    for _ in 0..10 {
        let pkt = recv_client_packet(&mut client_rx).await;
        if let HostPacket::SystemNotice(msg) = pkt {
            assert_eq!(msg, "You were kicked");
            saw_kick = true;
            break;
        }
    }
    assert!(saw_kick, "kicked client did not receive kick notice");
}

#[tokio::test]
async fn host_leave_sends_host_left_notice() {
    let (addr, host_out, mut host_rx, host_handle) = setup_host().await;
    let _ = drain_until_user_count(&mut host_rx, 1).await;

    let (_client_out, mut client_rx, _client_handle) = connect_client(addr, "carol").await;
    let _ = drain_until_user_count(&mut host_rx, 2).await;
    let _ = drain_client_until_user_count(&mut client_rx, 2).await;

    drop(host_out); // host leaves
    let mut saw_left = false;
    for _ in 0..10 {
        let pkt = recv_client_packet(&mut client_rx).await;
        if let HostPacket::SystemNotice(msg) = pkt {
            assert_eq!(msg, "Host left the chat");
            saw_left = true;
            break;
        }
    }
    assert!(saw_left, "client did not receive host-left notice");
    let _ = timeout(T, host_handle).await;
}

#[tokio::test]
async fn host_ignores_oversized_client_message() {
    let (addr, _host_out, mut host_rx, _host_handle) = setup_host().await;
    let _ = drain_until_user_count(&mut host_rx, 1).await;
    let (client_out, mut client_rx, _client_handle) = connect_client(addr, "dave").await;
    let _ = drain_until_user_count(&mut host_rx, 2).await;
    let _ = drain_client_until_user_count(&mut client_rx, 2).await;

    let big = "a".repeat(MAX_CHAT_MESSAGE_BYTES + 1);
    timeout(T, client_out.send(big))
        .await
        .expect("send big timeout")
        .expect("send big");
    let res = timeout(Duration::from_millis(300), host_rx.recv()).await;
    match res {
        Err(_) => {}
        Ok(Some(HostEvent::Packet(HostPacket::Message { text, .. }))) => {
            panic!("oversized message was forwarded (len={})", text.len());
        }
        Ok(_) => {}
    }

    // normal message still works
    timeout(T, client_out.send("ok".to_string()))
        .await
        .expect("send ok timeout")
        .expect("send ok");
    loop {
        if let HostEvent::Packet(HostPacket::Message { text, .. }) =
            recv_host_event(&mut host_rx).await
        {
            assert_eq!(text, "ok");
            break;
        }
    }
}
