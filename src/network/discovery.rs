use std::{
    net::{IpAddr, Ipv4Addr},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use color_eyre::Result;
use tokio::{net::UdpSocket, time::interval};

use crate::{
    network::{
        network_info::NetworkInfo,
        protocol::{DISCOVERY_PACKET, MAX_BEACON_PACKET_SIZE, PORT},
    },
    ui::profile::username::MAX_USERNAME_LEN,
};

pub struct DiscoveredHost {
    pub ip: Ipv4Addr,
    pub hostname: String,
}

pub async fn broadcast_beacon(
    netinfo: NetworkInfo,
    username: String,
    is_open: Arc<AtomicBool>,
) -> Result<()> {
    let socket = UdpSocket::bind((netinfo.local_ipv4, 0)).await?;
    socket.set_broadcast(true)?;

    let destination = (netinfo.broadcast, PORT);
    let payload = format!("{DISCOVERY_PACKET}:{username}");
    let mut ticker = interval(Duration::from_millis(250));

    loop {
        ticker.tick().await;
        if is_open.load(Ordering::Relaxed) {
            let _ = socket.send_to(payload.as_bytes(), destination).await;
        }
    }
}

pub async fn bind_discovery_port() -> Result<UdpSocket> {
    Ok(UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT)).await?)
}

pub async fn discover_host(socket: &UdpSocket, netinfo: NetworkInfo) -> Result<DiscoveredHost> {
    let mut buf = [0u8; MAX_BEACON_PACKET_SIZE];

    loop {
        let (n, sender) = socket.recv_from(&mut buf).await?;

        let Ok(received_text) = str::from_utf8(&buf[..n]) else {
            continue;
        };
        let Some((identifier, raw_hostname)) = received_text.split_once(':') else {
            continue;
        };

        if DISCOVERY_PACKET != identifier {
            continue;
        }

        let hostname: String = raw_hostname
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_USERNAME_LEN)
            .collect();

        if hostname.is_empty() {
            continue;
        }

        if let IpAddr::V4(sender_ip) = sender.ip()
            && sender_ip != netinfo.local_ipv4
        {
            return Ok(DiscoveredHost {
                ip: sender_ip,
                hostname,
            });
        }
    }
}
