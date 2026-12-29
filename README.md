# LAN Party

A terminal chat application for LANs.

## Screenshots

<table>
  <tr>
    <td align="center">
      <img src="assets/screenshots/homescreen.png" width="400"/><br/>
      <sub><b>Home menu</b></sub>
    </td>
    <td align="center">
      <img src="assets/screenshots/profile.png" width="400"/><br/>
      <sub><b>User profile</b></sub>
    </td>
  </tr>
  <tr>
    <td align="center">
      <img src="assets/screenshots/group_chat_menu.png" width="400"/><br/>
      <sub><b>Group chat menu</b></sub>
    </td>
    <td align="center">
      <img src="assets/screenshots/group_chat.png" width="400"/><br/>
      <sub><b>Group chat</b></sub>
    </td>
  </tr>
</table>

## Features

- Group chat with automatic host discovery, or join by IP
- Host controls: kick and mute
- Themes and custom usernames

Direct chat and file transfer are coming soon.

## Installation

### Shell script (macOS & Linux)

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/0x10sanju/lanparty/releases/download/v0.3.2/lanparty-installer.sh | sh
```

### PowerShell script (Windows)

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/0x10sanju/lanparty/releases/download/v0.3.2/lanparty-installer.ps1 | iex"
```

### Homebrew (macOS & Linux)

```bash
brew install 0x10sanju/tap/lanparty
```

### Cargo

```bash
cargo install lanparty
```

### Prebuilt binaries

Download the archive for your platform from the [latest release](https://github.com/0x10sanju/lanparty/releases/latest):

| Archive | Platform | Target |
|---|---|---|
| `lanparty-aarch64-apple-darwin.tar.xz` | Apple Silicon macOS | `aarch64-apple-darwin` |
| `lanparty-x86_64-apple-darwin.tar.xz` | Intel macOS | `x86_64-apple-darwin` |
| `lanparty-x86_64-pc-windows-msvc.zip` | x64 Windows | `x86_64-pc-windows-msvc` |
| `lanparty-aarch64-pc-windows-msvc.zip` | ARM64 Windows | `aarch64-pc-windows-msvc` |
| `lanparty-x86_64-unknown-linux-gnu.tar.xz` | x64 Linux | `x86_64-unknown-linux-gnu` |
| `lanparty-aarch64-unknown-linux-gnu.tar.xz` | ARM64 Linux | `aarch64-unknown-linux-gnu` |

Checksum files are published alongside each archive on the release page.

## Usage

Run `lanparty`. One person picks **Group chat → Host**, and the others pick **Client** on the same network.

If a firewall is on, the host needs TCP port 55555 open, and clients need UDP port 55555 open for discovery.

| Command | What it does |
|---|---|
| `/leave` | Leave the chat |
| `/quit`, `/exit` | Close the app |
| `/kick <ip>` | Remove a user (host only) |
| `/mute <ip>` | Mute or unmute a user (host only) |

Messages are not encrypted, so don't send passwords. Everyone needs the same version.

## License

GPL-3.0
