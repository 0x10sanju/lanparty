use bytes::Bytes;
use color_eyre::{Result, eyre::bail};
use serde::{Serialize, de::DeserializeOwned};
use tokio::net::TcpStream;
use tokio_util::codec::{Framed, LengthDelimitedCodec};

use crate::network::protocol::MAX_PACKET_SIZE;

pub type Connection = Framed<TcpStream, LengthDelimitedCodec>;

pub fn frame_rule(stream: TcpStream) -> Connection {
    let codec = LengthDelimitedCodec::builder()
        .max_frame_length(MAX_PACKET_SIZE)
        .new_codec();
    Framed::new(stream, codec)
}

pub fn encode<T: Serialize>(packet: &T) -> Result<Bytes> {
    let bytes = bincode::serde::encode_to_vec(packet, bincode::config::standard())?;

    if bytes.len() > MAX_PACKET_SIZE {
        bail!("Packet too large: {}", bytes.len());
    }

    Ok(bytes.into())
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let config = bincode::config::standard().with_limit::<MAX_PACKET_SIZE>();
    let (packet, _) = bincode::serde::decode_from_slice(bytes, config)?;

    Ok(packet)
}
