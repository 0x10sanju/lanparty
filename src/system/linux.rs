use std::{
    fs,
    net::IpAddr,
    process::{Command, Stdio},
};

// Planned to be removed soon
pub fn ip_command_exists() -> bool {
    Command::new("ip")
        .arg("-V")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub fn command_to_install_ip() -> Option<&'static str> {
    let content = fs::read_to_string("/etc/os-release")
        .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
        .ok()?;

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
