use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, TcpListener, UdpSocket};

use super::{Connection, NetError};

/// Somebody who never stops connecting must not keep the game from doing anything else.
const MAX_CONNECTIONS_AT_ONCE: usize = 128;

#[cfg(target_os = "linux")]
fn default_gateway() -> Option<Ipv4Addr> {
    let content = std::fs::read_to_string("/proc/net/route").ok()?;
    for line in content.lines().skip(1) {
        // Interface, destination, gateway, flags, three counters, mask. VPNs like to add a route to
        // half of the internet, which has the same destination but another mask.
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 8 && fields[1] == "00000000" && fields[7] == "00000000" {
            let gw = u32::from_str_radix(fields[2], 16).ok()?;
            if gw != 0 {
                let b = gw.to_ne_bytes();
                return Some(Ipv4Addr::new(b[0], b[1], b[2], b[3]));
            }
        }
    }
    None
}

/// Where the system has the program that knows all routes. By its name alone, another one could be
/// started: the first one in the PATH, and on Windows even one that lies next to the game.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn route_program() -> Option<std::path::PathBuf> {
    if cfg!(target_os = "macos") {
        return Some("/sbin/route".into());
    }
    let windows = std::path::PathBuf::from(std::env::var_os("SystemRoot")?);
    Some(windows.join("System32").join("route.exe"))
}

#[cfg(target_os = "macos")]
fn default_gateway() -> Option<Ipv4Addr> {
    let output = std::process::Command::new(route_program()?)
        .args(["-n", "get", "default"])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(gw) = line.trim().strip_prefix("gateway:") {
            return gw.trim().parse().ok();
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn default_gateway() -> Option<Ipv4Addr> {
    let output = std::process::Command::new(route_program()?)
        .args(["print", "0.0.0.0"])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 3 && fields[0] == "0.0.0.0" && fields[1] == "0.0.0.0" {
            return fields[2].parse().ok();
        }
    }
    None
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn default_gateway() -> Option<Ipv4Addr> {
    None
}

/// The address of this machine that other players on the LAN can most likely reach. On macOS and
/// Windows this waits for a system command.
pub fn local_ip() -> Option<IpAddr> {
    // "Connecting" a UDP socket sends nothing, it only makes the system pick a route.
    let route_to = |target: Ipv4Addr| -> Option<IpAddr> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
        socket.connect((target, 80)).ok()?;
        Some(socket.local_addr().ok()?.ip())
    };
    default_gateway()
        .and_then(route_to)
        .or_else(|| route_to(Ipv4Addr::new(8, 8, 8, 8)))
}

/// Waits for an opponent without blocking.
pub struct Listener(TcpListener);

impl Listener {
    pub fn bind(port: u16) -> Result<Self, NetError> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        listener.set_nonblocking(true)?;
        Ok(Self(listener))
    }

    /// The connections that have come in since the last call, up to a limit. One that already broke
    /// again is nothing to worry the host about.
    pub fn incoming(&self) -> impl Iterator<Item = Connection> {
        self.0
            .incoming()
            .take(MAX_CONNECTIONS_AT_ONCE)
            .take_while(|stream| !matches!(stream, Err(e) if e.kind() == ErrorKind::WouldBlock))
            .filter_map(|stream| Connection::new(stream.ok()?).ok())
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpStream;
    use std::time::Duration;
    use std::{io, thread};

    use super::super::transport::tests::eventually;
    use super::super::{Connecting, NetMessage};
    use super::*;

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    #[test]
    fn the_routes_are_told_by_the_system_itself() {
        assert!(route_program().unwrap().is_file());
    }

    #[test]
    fn players_meet_at_the_port_of_the_host() {
        let listener = Listener::bind(0).unwrap();
        let address = listener.0.local_addr().unwrap();
        // Not only programs on the same computer can reach it.
        assert!(address.ip().is_unspecified());
        assert!(listener.incoming().next().is_none());

        let connect = || Connecting::to((Ipv4Addr::LOCALHOST, address.port()).into());
        let mut connecting = connect();
        let mut client = eventually(|| connecting.poll().unwrap());
        let mut host = eventually(|| listener.incoming().next());
        client.send(&NetMessage::Ready);
        assert_eq!(eventually(|| host.try_recv().unwrap()), NetMessage::Ready);

        let in_use = Listener::bind(address.port()).err();
        assert_eq!(in_use, Some(NetError::Io(io::ErrorKind::AddrInUse)));
        drop(listener);
        let mut connecting = connect();
        let refused = eventually(|| connecting.poll().err());
        assert_eq!(refused, NetError::Io(io::ErrorKind::ConnectionRefused));
    }

    /// A friend may stand behind many strangers.
    #[test]
    fn nobody_has_to_queue() {
        let listener = Listener::bind(0).unwrap();
        let port = listener.0.local_addr().unwrap().port();
        let crowd = [(); 20].map(|()| TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap());
        thread::sleep(Duration::from_millis(50));
        assert_eq!(listener.incoming().count(), crowd.len());
    }
}
