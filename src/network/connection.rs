use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex},
};

use bytes::Bytes;
use color_eyre::{Result, eyre::bail};
use futures_util::{SinkExt, StreamExt};
use serde::{Serialize, de::DeserializeOwned};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{broadcast, mpsc},
    task::JoinSet,
};
use tokio_util::codec::{Framed, LengthDelimitedCodec};

use crate::{
    network::protocol::{ClientPacket, HostPacket, MAX_PACKET_SIZE, PROTOCOL_VERSION, User},
    system::username::MAX_USERNAME_LEN,
};

type Connection = Framed<TcpStream, LengthDelimitedCodec>;
type Users = Arc<Mutex<Vec<User>>>;
type Connections = Arc<Mutex<HashMap<Ipv4Addr, u64>>>;

pub const CHANNEL_CAPACITY: usize = 128;

pub fn frame_rule(stream: TcpStream) -> Connection {
    let codec = LengthDelimitedCodec::builder()
        .max_frame_length(MAX_PACKET_SIZE)
        .new_codec();
    Framed::new(stream, codec)
}

fn encode<T: Serialize>(packet: &T) -> Result<Bytes> {
    let bytes = bincode::serde::encode_to_vec(packet, bincode::config::standard())?;

    if bytes.len() > MAX_PACKET_SIZE {
        bail!("Packet too large: {}", bytes.len());
    }

    Ok(bytes.into())
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let config = bincode::config::standard().with_limit::<MAX_PACKET_SIZE>();
    let (packet, _) = bincode::serde::decode_from_slice(bytes, config)?;

    Ok(packet)
}

fn send_user_list(list: &[User], to_everyone: &broadcast::Sender<Bytes>) {
    if let Ok(bytes) = encode(&HostPacket::UserList(list.to_vec())) {
        let _ = to_everyone.send(bytes);
    }
}

async fn serve(
    stream: TcpStream,
    connection_id: u64,
    users: Users,
    connections: Connections,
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

    // Add or update user
    {
        let mut list = users.lock().unwrap();
        connections.lock().unwrap().insert(ip, connection_id);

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

        send_user_list(&list, &to_everyone);
    }

    // Listen for and send client messages
    loop {
        tokio::select! {
            frame = connection.next() => {
                let Some(Ok(frame)) = frame else {
                    break;
                };

                if let Ok(ClientPacket::Message(text)) = decode(&frame) {
                    let packet = HostPacket::Message {
                        from: ip,
                        text,
                    };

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
    let mut list = users.lock().unwrap();

    if connections.lock().unwrap().get(&ip) != Some(&connection_id) {
        return Ok(());
    }

    if let Some(user) = list.iter_mut().find(|user| user.ip == ip) {
        user.online = false;
    }

    send_user_list(&list, &to_everyone);

    Ok(())
}

// Host
pub async fn host(
    listener: TcpListener,
    host_ip: Ipv4Addr,
    username: String,
    events: mpsc::Sender<HostPacket>,
    mut outgoing: mpsc::Receiver<String>,
) -> Result<()> {
    let users = Users::default();
    let connections = Connections::default();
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
                    to_everyone.clone(),
                ));
                next_id += 1;
            }

            text = outgoing.recv() => {
                let Some(text) = text else {
                    return Ok(());
                };

                let packet = HostPacket::Message { from: host_ip, text };

                if let Ok(bytes) = encode(&packet) {
                    let _ = to_everyone.send(bytes);
                }
            }

            update = host_updates.recv() => {
                match update {
                    Ok(bytes) => {
                        if let Ok(packet) = decode::<HostPacket>(&bytes) {
                            if events.send(packet).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }

            Some(_) = clients.join_next() => {}
        }
    }

    Ok(())
}

pub async fn join(
    addr: SocketAddr,
    username: String,
    events: mpsc::Sender<HostPacket>,
    mut outgoing: mpsc::Receiver<String>,
) -> Result<()> {
    let stream = TcpStream::connect(addr).await?;
    let mut connection = frame_rule(stream);

    let packet = ClientPacket::Join {
        version: PROTOCOL_VERSION,
        username,
    };
    connection.send(encode(&packet)?).await?;

    loop {
        tokio::select! {
            frame = connection.next() => {
                let Some(frame) = frame else { bail!("Host closed the chat") };
                let bytes = frame?;
                if let Ok(packet) = decode::<HostPacket>(&bytes) {
                    events.send(packet).await?;
                }
            }
            text = outgoing.recv() => {
                let Some(text) = text else { return Ok(()) };
                connection.send(encode(&ClientPacket::Message(text))?).await?;
            }
        }
    }
}
