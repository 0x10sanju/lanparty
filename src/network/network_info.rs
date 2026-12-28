use std::net::{IpAddr, Ipv4Addr, UdpSocket};

use color_eyre::{Result, eyre::eyre};

#[derive(Clone)]
pub struct NetworkInfo {
    pub local_ipv4: Ipv4Addr,
    pub broadcast: Ipv4Addr,
}

impl NetworkInfo {
    pub fn detect() -> Result<Self> {
        let ipv4 = primary_ipv4().ok_or_else(|| eyre!("No Active LAN Interface Found"))?;
        let broadcast = Ipv4Addr::BROADCAST;

        Ok(Self {
            local_ipv4: ipv4,
            broadcast,
        })
    }
}

fn primary_ipv4() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket
        .connect("192.0.2.1:80")
        .or_else(|_| socket.connect("192.168.0.1:80"))
        .ok()?;

    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_loopback() => Some(ip),
        _ => None,
    }
}
