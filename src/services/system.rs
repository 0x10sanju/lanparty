use std::{
    fs,
    net::IpAddr,
    process::{Command, Stdio},
};

pub fn ip_command_exists() -> bool {
    Command::new("ip")
        .arg("-V")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn get_os_release() -> Option<String> {
    fs::read_to_string("/etc/os-release")
        .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
        .ok()
}

pub fn command_to_install_ip() -> Option<&'static str> {
    let content = get_os_release()?;

    let mut id = None;
    let mut id_like = None;

    for line in content.lines() {
        let line = line.trim();
        if let Some(val) = line.strip_prefix("ID=") {
            id = Some(val.trim_matches(&['"', '\'']));
        } else if let Some(val) = line.strip_prefix("ID_LIKE=") {
            id_like = Some(val.trim_matches(&['"', '\'']));
        }
    }

    let candidates = id
        .into_iter()
        .chain(id_like.into_iter().flat_map(|s| s.split_whitespace()));

    for candidate in candidates {
        match candidate {
            "arch" => return Some("pacman -S --needed iproute2"),
            "ubuntu" | "debian" => return Some("apt install iproute2"),
            "fedora" | "rhel" | "centos" => return Some("dnf install iproute"),
            "alpine" => return Some("apk add iproute2"),
            "opensuse" | "opensuse-tumbleweed" | "suse" => return Some("zypper install iproute2"),
            "void" => return Some("xbps-install -S iproute2"),
            _ => {}
        }
    }
    None
}

// fn get_os_ids() -> Option<(String, Option<String>)> {
//     let output = fs::read_to_string("/etc/os-release")
//         .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
//         .ok()?;
//
//     let (mut id, mut id_like): (Option<String>, Option<String>) = (None, None);
//
//     for line in output.lines() {
//         let line = line.trim();
//         if let Some(val) = line.strip_prefix("ID=") && id != None {
//             id = Some(val.trim_matches(&['"', '\'']).to_string())
//         } else if let Some(val) = line.strip_prefix("ID_LIKE=") && id_like != None {
//             id_like = Some(val.trim_matches(&['"', '\'']).to_string())
//         }
//     }
// }
//
// pub fn command_to_install_ip() -> Option<&'static str> {
//     if let Some(os) = get_os_ids() {
//         match os.as_str() {
//             "arch" => Some("pacman -S --needed iproute2"),
//             "debian" | "ubuntu" => Some("apt install iproute2"),
//             "fedora" => Some("dnf install iproute"),
//             _ => None,
//         }
//     } else {
//         None
//     }
//
//     // match get_os_id()?.as_str() {
//     //     "arch" => Some("pacman -S --needed iproute2"),
//     //     _ => None
//     // }
// }

pub fn get_network_interface_and_user_ip() -> std::io::Result<(String, String)> {
    if let Ok(output) = Command::new("ip")
        .args(["route", "get", "8.8.8.8"])
        .output()
    {
        let mut interface = String::new();
        let mut user_ip = String::new();

        let text = String::from_utf8_lossy(&output.stdout);
        let mut words = text.split_whitespace();
        while let Some(word) = words.next() {
            if word == "dev"
                && let Some(v1) = words.next()
            {
                interface = v1.to_string();
            } else if word == "src"
                && let Some(v2) = words.next()
            {
                user_ip = v2.to_string();
            }
        }

        return Ok((interface, user_ip));
    }

    Err(std::io::Error::other(
        "Failed to get network interface and user IP",
    ))
}

pub fn get_broadcast_addr(interface: &str) -> std::io::Result<String> {
    if let Ok(output) = Command::new("ip")
        .args(["address", "show", interface])
        .output()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let mut words = line.split_whitespace();
            while let Some(w1) = words.next() {
                if w1 == "inet" {
                    while let Some(w2) = words.next() {
                        if w2 == "brd"
                            && let Some(broadcast) = words.next()
                        {
                            return Ok(broadcast.to_string());
                        }
                    }
                }
            }
        }
    }

    Err(std::io::Error::other("Failed to get broadcast address"))
}

pub fn get_local_ip() -> Option<IpAddr> {
    if let Ok(output) = Command::new("ip")
        .args(["route", "get", "8.8.8.8"])
        .output()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        let mut words = text.split_whitespace();
        while let Some(word) = words.next() {
            if word == "src"
                && let Some(ip) = words.next()
                && let Ok(ip) = ip.parse::<IpAddr>()
            {
                return Some(ip);
            }
        }
    }
    None
}
