use std::{
    net::SocketAddr,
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
    network::protocol::{
        ClientPacket, HostPacket, MAX_PACKET_SIZE, PROTOCOL_VERSION, User, UserID,
    },
    system::username::MAX_USERNAME_LEN,
};

type Users = Arc<Mutex<Vec<User>>>;
type Connection = Framed<TcpStream, LengthDelimitedCodec>;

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
    id: UserID,
    users: Users,
    to_everyone: broadcast::Sender<Bytes>,
) -> Result<()> {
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

    connection
        .send(encode(&HostPacket::Welcome { your_id: id })?)
        .await?;

    {
        let mut list = users.lock().unwrap();
        list.push(User { id, username });
        send_user_list(&list, &to_everyone);
    }

    loop {
        tokio::select! {
            frame = connection.next() => {
                let Some(Ok(frame)) = frame else { break };
                if let Ok(ClientPacket::Message(text)) = decode(&frame) {
                    let packet = HostPacket::Message {from: id, text};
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

    let mut list = users.lock().unwrap();
    list.retain(|user| user.id != id);
    send_user_list(&list, &to_everyone);
    Ok(())
}

// Host
pub async fn host(
    listener: TcpListener,
    username: String,
    events: mpsc::Sender<HostPacket>,
    mut outgoing: mpsc::Receiver<String>,
) -> Result<()> {
    let users = Users::default();
    let (to_everyone, mut host_updates) = broadcast::channel::<Bytes>(CHANNEL_CAPACITY);
    let mut clients = JoinSet::new();
    let mut next_id: UserID = 1;

    // Host init
    {
        let mut list = users.lock().unwrap();
        list.push(User { id: 0, username });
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
                    to_everyone.clone(),
                ));
                next_id += 1;
            }

            text = outgoing.recv() => {
                let Some(text) = text else {
                    return Ok(());
                };

                let packet = HostPacket::Message { from: 0, text };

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
                events.send(decode(&frame?)?).await?;
            }
            text = outgoing.recv() => {
                let Some(text) = text else { return Ok(()) };
                connection.send(encode(&ClientPacket::Message(text))?).await?;
            }
        }
    }
}
