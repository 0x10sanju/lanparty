use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use color_eyre::Result;
use tokio::{
    net::TcpListener,
    sync::{mpsc, watch},
    task::JoinHandle,
};

use crate::network::{
    discovery::{self, DiscoveredHost},
    group_chat::{self, CHANNEL_CAPACITY, HostEvent},
    network_info::NetworkInfo,
    protocol::{HostOutgoing, HostPacket, PORT},
};

/// Event and outgoing-message channels for an active group chat session.
struct GroupSession {
    events_rx: mpsc::Receiver<HostPacket>,
    outgoing_tx: mpsc::Sender<String>,
    beacon_open: Option<Arc<AtomicBool>>,
}

impl GroupSession {
    fn send(&self, message: String) -> bool {
        self.outgoing_tx.try_send(message).is_ok()
    }
}

struct HostSession {
    events_rx: mpsc::Receiver<HostEvent>,
    outgoing_tx: mpsc::Sender<HostOutgoing>,
    beacon_open: Arc<AtomicBool>,
}

impl HostSession {
    fn send(&self, message: HostOutgoing) -> bool {
        self.outgoing_tx.try_send(message).is_ok()
    }
}

impl Drop for HostSession {
    fn drop(&mut self) {
        self.beacon_open.store(false, Ordering::Relaxed);
    }
}

impl Drop for GroupSession {
    fn drop(&mut self) {
        if let Some(flag) = &self.beacon_open {
            flag.store(false, Ordering::Relaxed);
        }
    }
}

#[derive(Clone, Debug)]
pub struct JoinAttempt {
    pub attempt: u64,
    pub ip: Ipv4Addr,
}

#[derive(Clone, Debug)]
pub enum ClientJoinEvent {
    Connected(JoinAttempt),
    Failed {
        attempt: JoinAttempt,
        message: String,
    },
}

pub struct NetworkEvents {
    pub discovered: Vec<DiscoveredHost>,
    pub errors: Vec<String>,
    pub host_events: Vec<HostEvent>,
    pub client_packets: Vec<HostPacket>,
    pub client_join_events: Vec<ClientJoinEvent>,
}

/// Owns the background network tasks and bridges them to the UI event loop.
pub struct Network {
    netinfo: Option<NetworkInfo>,
    discovered_tx: mpsc::Sender<DiscoveredHost>,
    discovered_rx: mpsc::Receiver<DiscoveredHost>,
    error_tx: mpsc::Sender<String>,
    error_rx: mpsc::Receiver<String>,
    discovery_shutdown: watch::Sender<bool>,
    discovery_started: bool,
    host_session: Option<HostSession>,
    client_session: Option<GroupSession>,
    join_task: Option<JoinHandle<()>>,
    join_rx: mpsc::Receiver<ClientJoinEvent>,
    join_tx: mpsc::Sender<ClientJoinEvent>,
}

impl Network {
    /// Detects the local network and prepares the channels used by sessions.
    pub fn new() -> (Self, Result<NetworkInfo>) {
        let (discovered_tx, discovered_rx) = mpsc::channel(64);
        let (error_tx, error_rx) = mpsc::channel(32);
        let (discovery_shutdown, _) = watch::channel(false);
        let (join_tx, join_rx) = mpsc::channel(8);
        let detected = NetworkInfo::detect();

        let network = Self {
            netinfo: detected.as_ref().ok().cloned(),
            discovered_tx,
            discovered_rx,
            error_tx,
            error_rx,
            discovery_shutdown,
            discovery_started: false,
            host_session: None,
            client_session: None,
            join_task: None,
            join_rx,
            join_tx,
        };

        (network, detected)
    }

    /// Drains all pending network events for the UI event loop to apply.
    pub fn drain(&mut self) -> NetworkEvents {
        let mut events = NetworkEvents {
            discovered: Vec::new(),
            errors: Vec::new(),
            host_events: Vec::new(),
            client_packets: Vec::new(),
            client_join_events: Vec::new(),
        };

        while let Ok(discovered) = self.discovered_rx.try_recv() {
            events.discovered.push(discovered);
        }

        while let Ok(err_msg) = self.error_rx.try_recv() {
            events.errors.push(err_msg);
        }

        if let Some(session) = self.host_session.as_mut() {
            while let Ok(event) = session.events_rx.try_recv() {
                events.host_events.push(event);
            }
        }

        if let Some(session) = self.client_session.as_mut() {
            while let Ok(packet) = session.events_rx.try_recv() {
                events.client_packets.push(packet);
            }
        }

        while let Ok(event) = self.join_rx.try_recv() {
            events.client_join_events.push(event);
        }

        events
    }

    /// Starts hosting a group chat and advertising the host beacon.
    pub fn start_host(&mut self, username: &str) {
        if self.host_session.is_some() {
            return;
        }
        let Some(info) = self.netinfo.clone() else {
            return;
        };

        let (events_tx, events_rx) = mpsc::channel(CHANNEL_CAPACITY);
        let (outgoing_tx, outgoing_rx) = mpsc::channel(CHANNEL_CAPACITY);
        let beacon_open = Arc::new(AtomicBool::new(true));

        let beacon_info = info.clone();
        let beacon_flag = beacon_open.clone();
        let beacon_name = username.to_string();
        let beacon_err = self.error_tx.clone();
        tokio::spawn(async move {
            if let Err(err) =
                discovery::broadcast_beacon(beacon_info, beacon_name, beacon_flag).await
            {
                let _ = beacon_err.send(format!("Beacon error: {err}")).await;
            }
        });

        let host_err = self.error_tx.clone();
        let username = username.to_string();
        tokio::spawn(async move {
            match TcpListener::bind((info.local_ipv4, PORT)).await {
                Ok(listener) => {
                    if let Err(err) = group_chat::host(
                        listener,
                        info.local_ipv4,
                        username,
                        events_tx,
                        outgoing_rx,
                    )
                    .await
                    {
                        let _ = host_err.send(format!("Host error: {err}")).await;
                    }
                }
                Err(err) => {
                    let _ = host_err.send(format!("Bind error: {err}")).await;
                }
            }
        });

        self.host_session = Some(HostSession {
            events_rx,
            outgoing_tx,
            beacon_open,
        });
    }

    /// Starts listening for host beacons on the LAN.
    pub fn start_discovery(&mut self) {
        if self.discovery_started {
            return;
        }
        let Some(info) = self.netinfo.clone() else {
            return;
        };
        self.discovery_started = true;

        let tx = self.discovered_tx.clone();
        let err_tx = self.error_tx.clone();
        let mut shutdown = self.discovery_shutdown.subscribe();
        tokio::spawn(async move {
            match discovery::bind_discovery_port().await {
                Ok(socket) => loop {
                    tokio::select! {
                        _ = shutdown.changed() => break,
                        result = discovery::discover_host(&socket, info.clone()) => match result {
                            Ok(host_info) => {
                                if tx.send(host_info).await.is_err() {
                                    break;
                                }
                            }
                            Err(err) => {
                                let _ = err_tx.send(format!("Discovery error: {err}")).await;
                                break;
                            }
                        },
                    }
                },
                Err(err) => {
                    let _ = err_tx.send(format!("Discovery bind error: {err}")).await;
                }
            }
        });
    }

    /// Connects to the chosen group chat host.
    pub fn join_host(&mut self, ip: Ipv4Addr, username: &str, attempt: u64) {
        if self.client_session.is_some() || self.join_task.is_some() {
            return;
        }

        let (events_tx, events_rx) = mpsc::channel(CHANNEL_CAPACITY);
        let (outgoing_tx, outgoing_rx) = mpsc::channel(CHANNEL_CAPACITY);
        let addr = SocketAddr::new(IpAddr::V4(ip), PORT);
        let username = username.to_string();
        let join_tx = self.join_tx.clone();
        let attempt_info = JoinAttempt { attempt, ip };

        let handle = tokio::spawn(async move {
            let connect = tokio::time::timeout(
                Duration::from_secs(5),
                group_chat::connect(addr, username, events_tx.clone()),
            )
            .await;

            match connect {
                Ok(Ok(connection)) => {
                    let _ = join_tx
                        .send(ClientJoinEvent::Connected(attempt_info.clone()))
                        .await;
                    if let Err(err) =
                        group_chat::run_client(connection, events_tx, outgoing_rx).await
                    {
                        let _ = join_tx
                            .send(ClientJoinEvent::Failed {
                                attempt: attempt_info,
                                message: err.to_string(),
                            })
                            .await;
                    }
                }
                Ok(Err(_err)) => {
                    let _ = join_tx
                        .send(ClientJoinEvent::Failed {
                            attempt: attempt_info,
                            message: format!("Couldn't reach {ip}"),
                        })
                        .await;
                }
                Err(_) => {
                    let _ = join_tx
                        .send(ClientJoinEvent::Failed {
                            attempt: attempt_info,
                            message: format!("Couldn't reach {ip}"),
                        })
                        .await;
                }
            }
        });

        self.join_task = Some(handle);
        self.client_session = Some(GroupSession {
            events_rx,
            outgoing_tx,
            beacon_open: None,
        });
    }

    pub fn cancel_join(&mut self) {
        if let Some(handle) = self.join_task.take() {
            handle.abort();
        }
        self.client_session = None;
    }

    pub fn finish_join(&mut self) {
        self.join_task = None;
    }

    pub fn send_host_message(&self, message: String) -> bool {
        self.host_session
            .as_ref()
            .is_some_and(|session| session.send(HostOutgoing::Chat(message)))
    }

    pub fn kick(&self, ip: Ipv4Addr) -> bool {
        self.host_session
            .as_ref()
            .is_some_and(|session| session.send(HostOutgoing::Kick(ip)))
    }

    pub fn mute(&self, ip: Ipv4Addr) -> bool {
        self.host_session
            .as_ref()
            .is_some_and(|session| session.send(HostOutgoing::Mute(ip)))
    }

    pub fn send_client_message(&self, message: String) -> bool {
        self.client_session
            .as_ref()
            .is_some_and(|session| session.send(message))
    }

    pub fn leave_group(&mut self) {
        if let Some(handle) = self.join_task.take() {
            handle.abort();
        }
        self.join_task = None;
        self.host_session = None;
        self.client_session = None;
        // Stop discovery so a fresh listener can be started on next join.
        let _ = self.discovery_shutdown.send(true);
        self.discovery_started = false;
        let (discovery_shutdown, _) = watch::channel(false);
        self.discovery_shutdown = discovery_shutdown;
    }

    pub fn shutdown(&mut self) {
        let _ = self.discovery_shutdown.send(true);
        if let Some(handle) = self.join_task.take() {
            handle.abort();
        }
        self.host_session = None;
        self.client_session = None;
    }
}
