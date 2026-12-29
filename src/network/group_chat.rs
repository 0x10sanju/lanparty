use std::{
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex},
};

use bytes::Bytes;
use color_eyre::{Result, eyre::bail};
use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{broadcast, mpsc},
    task::JoinSet,
};
use tokio_util::codec::Framed;

use crate::{
    network::{
        framing::{decode, encode, frame_rule},
        protocol::{
            ClientPacket, HostOutgoing, HostPacket, MAX_CHAT_MESSAGE_BYTES, PROTOCOL_VERSION, User,
        },
    },
    ui::profile::username::MAX_USERNAME_LEN,
};

type Users = Arc<Mutex<Vec<User>>>;
type Connections = Arc<Mutex<HashMap<Ipv4Addr, u64>>>;
type Directs = Arc<Mutex<HashMap<Ipv4Addr, (u64, mpsc::Sender<DirectMsg>)>>>;
type Muted = Arc<Mutex<HashSet<Ipv4Addr>>>;

pub const CHANNEL_CAPACITY: usize = 128;

#[derive(Clone, Debug)]
pub enum HostEvent {
    Packet(HostPacket),
    MuteState { ip: Ipv4Addr, muted: bool },
}

enum DirectMsg {
    Packet(Bytes),
    Close,
}

fn send_user_list(list: &[User], to_everyone: &broadcast::Sender<Bytes>) {
    if let Ok(bytes) = encode(&HostPacket::UserList(list.to_vec())) {
        let _ = to_everyone.send(bytes);
    }
}

fn send_direct(directs: &Directs, ip: Ipv4Addr, msg: DirectMsg) {
    let tx = directs.lock().unwrap().get(&ip).map(|(_, tx)| tx.clone());
    if let Some(tx) = tx {
        let _ = tx.try_send(msg);
    }
}

fn send_direct_packet(directs: &Directs, ip: Ipv4Addr, packet: &HostPacket) {
    if let Ok(bytes) = encode(packet) {
        send_direct(directs, ip, DirectMsg::Packet(bytes));
    }
}

async fn serve(
    stream: TcpStream,
    connection_id: u64,
    users: Users,
    connections: Connections,
    directs: Directs,
    muted: Muted,
    to_everyone: broadcast::Sender<Bytes>,
) -> Result<()> {
    let ip = match stream.peer_addr()?.ip() {
        IpAddr::V4(ip) => ip,
        IpAddr::V6(_) => bail!("IPv4 is required"),
    };

    let mut connection = frame_rule(stream);

    let Some(first) = connection.next().await else {
        return Ok(());
    };

    let ClientPacket::Join { version, username } = decode(&first?)? else {
        return Ok(());
    };

    if version != PROTOCOL_VERSION {
        return Ok(());
    }

    let username: String = username.chars().take(MAX_USERNAME_LEN).collect();
    let mut updates = to_everyone.subscribe();
    let (direct_tx, mut direct_rx) = mpsc::channel::<DirectMsg>(64);

    // Add or update user
    let snapshot = {
        let mut list = users.lock().unwrap();
        connections.lock().unwrap().insert(ip, connection_id);
        directs
            .lock()
            .unwrap()
            .insert(ip, (connection_id, direct_tx));

        if let Some(user) = list.iter_mut().find(|user| user.ip == ip) {
            user.username = username;
            user.online = true;
        } else {
            list.push(User {
                ip,
                username,
                online: true,
            });
        }
        list.clone()
    };
    send_user_list(&snapshot, &to_everyone);

    // Listen for and send client messages
    loop {
        tokio::select! {
            biased;

            msg = direct_rx.recv() => {
                match msg {
                    Some(DirectMsg::Packet(bytes)) => {
                        if connection.send(bytes).await.is_err() {
                            break;
                        }
                    }
                    Some(DirectMsg::Close) | None => break,
                }
            }

            frame = connection.next() => {
                let Some(Ok(frame)) = frame else {
                    break;
                };

                if let Ok(ClientPacket::Message(text)) = decode(&frame) {
                    if text.len() > MAX_CHAT_MESSAGE_BYTES {
                        continue;
                    }
                    let is_muted = muted.lock().unwrap().contains(&ip);
                    if is_muted {
                        continue;
                    }
                    let packet = HostPacket::Message { from: ip, text };

                    if let Ok(bytes) = encode(&packet) {
                        let _ = to_everyone.send(bytes);
                    }
                }
            }

            update = updates.recv() => {
                match update {
                    Ok(bytes) => {
                        if connection.send(bytes).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }

    // When a user goes offline, flip the online status to false
    let should_mark_offline = {
        let mut conns = connections.lock().unwrap();
        if conns.get(&ip) != Some(&connection_id) {
            return Ok(());
        }
        conns.remove(&ip);
        let mut directs_map = directs.lock().unwrap();
        if directs_map
            .get(&ip)
            .is_some_and(|(id, _)| *id == connection_id)
        {
            directs_map.remove(&ip);
        }
        true
    };

    if should_mark_offline {
        let snapshot = {
            let mut list = users.lock().unwrap();
            if let Some(user) = list.iter_mut().find(|user| user.ip == ip) {
                user.online = false;
            }
            list.clone()
        };
        send_user_list(&snapshot, &to_everyone);
    }

    Ok(())
}

// Host
pub async fn host(
    listener: TcpListener,
    host_ip: Ipv4Addr,
    username: String,
    events: mpsc::Sender<HostEvent>,
    mut outgoing: mpsc::Receiver<HostOutgoing>,
) -> Result<()> {
    let users = Users::default();
    let connections = Connections::default();
    let directs: Directs = Arc::new(Mutex::new(HashMap::new()));
    let muted: Muted = Arc::new(Mutex::new(HashSet::new()));
    let (to_everyone, mut host_updates) = broadcast::channel::<Bytes>(CHANNEL_CAPACITY);
    let mut clients = JoinSet::new();
    let mut next_id: u64 = 1;

    // Host init
    {
        let mut list = users.lock().unwrap();
        list.push(User {
            ip: host_ip,
            username,
            online: true,
        });
        send_user_list(&list, &to_everyone);
    }

    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, _) = accepted?;
                clients.spawn(serve(
                    stream,
                    next_id,
                    users.clone(),
                    connections.clone(),
                    directs.clone(),
                    muted.clone(),
                    to_everyone.clone(),
                ));
                next_id += 1;
            }

            text = outgoing.recv() => {
                let Some(cmd) = text else {
                    let snapshot: Vec<mpsc::Sender<DirectMsg>> = {
                        let map = directs.lock().unwrap();
                        map.values().map(|(_, tx)| tx.clone()).collect()
                    };
                    for tx in snapshot {
                        if let Ok(bytes) =
                            encode(&HostPacket::SystemNotice("Host left the chat".to_string()))
                        {
                            let _ = tx.try_send(DirectMsg::Packet(bytes));
                        }
                        let _ = tx.try_send(DirectMsg::Close);
                    }
                    directs.lock().unwrap().clear();
                    let _ = tokio::time::timeout(std::time::Duration::from_millis(300), async {
                        while clients.join_next().await.is_some() {}
                    })
                    .await;
                    drop(to_everyone);
                    return Ok(());
                };

                match cmd {
                    HostOutgoing::Chat(text) => {
                        if text.len() > MAX_CHAT_MESSAGE_BYTES {
                            continue;
                        }
                        let packet = HostPacket::Message { from: host_ip, text };
                        if let Ok(bytes) = encode(&packet) {
                            let _ = to_everyone.send(bytes);
                        }
                    }
                    HostOutgoing::Kick(ip) => {
                        connections.lock().unwrap().remove(&ip);
                        let kicked_connection = directs
                            .lock()
                            .unwrap()
                            .get(&ip)
                            .map(|(id, tx)| (*id, tx.clone()));
                        let snapshot = {
                            let mut list = users.lock().unwrap();
                            if let Some(user) = list.iter_mut().find(|user| user.ip == ip) {
                                user.online = false;
                            }
                            list.clone()
                        };
                        send_user_list(&snapshot, &to_everyone);

                        if let Some((conn_id, tx)) = kicked_connection {
                            if let Ok(bytes) =
                                encode(&HostPacket::SystemNotice("You were kicked".to_string()))
                            {
                                let _ = tx.try_send(DirectMsg::Packet(bytes));
                            }
                            let _ = tx.try_send(DirectMsg::Close);
                            let mut directs_map = directs.lock().unwrap();
                            if directs_map.get(&ip).is_some_and(|(id, _)| *id == conn_id) {
                                directs_map.remove(&ip);
                            }
                        }
                    }
                    HostOutgoing::Mute(ip) => {
                        let now_muted = {
                            let mut set = muted.lock().unwrap();
                            if set.contains(&ip) {
                                set.remove(&ip);
                                false
                            } else {
                                set.insert(ip);
                                true
                            }
                        };
                        let notice = if now_muted { "You were muted" } else { "You were unmuted" };
                        send_direct_packet(&directs, ip, &HostPacket::SystemNotice(notice.to_string()));
                        let _ = events
                            .send(HostEvent::MuteState { ip, muted: now_muted })
                            .await;
                    }
                }
            }

            update = host_updates.recv() => {
                match update {
                    Ok(bytes) => {
                        if let Ok(packet) = decode::<HostPacket>(&bytes)
                            && events.send(HostEvent::Packet(packet)).await.is_err() {
                                break;
                            }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }

            Some(_) = clients.join_next(), if !clients.is_empty() => {}
        }
    }

    Ok(())
}

pub async fn connect(
    addr: SocketAddr,
    username: String,
    events: mpsc::Sender<HostPacket>,
) -> Result<Framed<TcpStream, tokio_util::codec::LengthDelimitedCodec>> {
    let stream = TcpStream::connect(addr).await?;
    let mut connection = frame_rule(stream);

    let packet = ClientPacket::Join {
        version: PROTOCOL_VERSION,
        username,
    };
    connection.send(encode(&packet)?).await?;

    loop {
        let Some(frame) = connection.next().await else {
            bail!("Host closed the chat");
        };
        let bytes = frame?;
        if let Ok(packet) = decode::<HostPacket>(&bytes) {
            let is_user_list = matches!(packet, HostPacket::UserList(_));
            events.send(packet).await?;
            if is_user_list {
                break;
            }
        }
    }

    Ok(connection)
}

pub async fn run_client(
    mut connection: Framed<TcpStream, tokio_util::codec::LengthDelimitedCodec>,
    events: mpsc::Sender<HostPacket>,
    mut outgoing: mpsc::Receiver<String>,
) -> Result<()> {
    let mut saw_host_left = false;
    loop {
        tokio::select! {
            frame = connection.next() => {
                let Some(frame) = frame else {
                    if saw_host_left {
                        bail!("Host left the chat");
                    }
                    bail!("Disconnected from the chat");
                };
                let bytes = frame?;
                if let Ok(packet) = decode::<HostPacket>(&bytes) {
                    if matches!(&packet, HostPacket::SystemNotice(t) if t == "Host left the chat") {
                        saw_host_left = true;
                    }
                    let is_kick = matches!(&packet, HostPacket::SystemNotice(t) if t == "You were kicked");
                    events.send(packet).await?;
                    if is_kick {
                        bail!("You were kicked");
                    }
                }
            }
            text = outgoing.recv() => {
                let Some(text) = text else { return Ok(()) };
                connection.send(encode(&ClientPacket::Message(text))?).await?;
            }
        }
    }
}

pub async fn join(
    addr: SocketAddr,
    username: String,
    events: mpsc::Sender<HostPacket>,
    outgoing: mpsc::Receiver<String>,
) -> Result<()> {
    let connection = connect(addr, username, events.clone()).await?;
    run_client(connection, events, outgoing).await
}
