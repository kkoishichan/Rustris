use std::collections::VecDeque;
use std::io;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::prompt::{self, Address};
use super::{CALM_POLL_INTERVAL, Exit, Failure, POLL_INTERVAL, duel, message, wait_for};
use crate::audio::Sfx;
use crate::game::Settings;
use crate::net::{self, Connecting, Connection, Handshake, Listener, NetError};
use crate::render::{self, Lobby, Panel, Screen, text};
use crate::storage::History;
use crate::ui::console::Console;

const HOST_TITLE: &str = "HOST GAME";
const JOIN_TITLE: &str = "JOIN GAME";
/// How long a peer may take to introduce itself. Anything can connect to an open port.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// How many may do so at the same time. Beyond that, the one who has taken longest has to go. A friend
/// needs less than a tenth of a second, so this leaves room for a thousand others in every second.
const MAX_GUESTS: usize = 128;

pub fn host(
    console: &mut Console,
    address: &mut Address,
    history: &mut History,
) -> io::Result<Exit> {
    // Versus is always played by the default rules.
    let rules = Settings::default();
    loop {
        let Some(port) = prompt::port(console, HOST_TITLE, address)? else {
            return Ok(Exit::VersusMenu);
        };
        let listener = match Listener::bind(port) {
            Ok(listener) => listener,
            Err(e) => {
                console.read(message(HOST_TITLE, &[format!("Port {port}")], Some(e)))?;
                continue;
            }
        };
        if let Some(conn) = wait_for_client(console, &listener, port, rules)? {
            // Nobody else can join from here on.
            drop(listener);
            // The host may be telling somebody the address right now.
            console.terminal.ring()?;
            return duel::run(console, conn, true, rules, history);
        }
    }
}

/// Listens until a client has completed the handshake. Returns `None` if the player does not want
/// to wait any longer. Whatever connects and turns out not to be a Rustris client is ignored.
fn wait_for_client(
    console: &mut Console,
    listener: &Listener,
    port: u16,
    settings: Settings,
) -> io::Result<Option<Connection>> {
    let ip = net::local_ip().map_or("No network".to_string(), |ip| ip.to_string());
    let mut error = String::new();
    // At first the cursor is on nothing, so nobody leaves by pressing Enter once too often.
    let mut stays = true;
    // Those that have connected but not introduced themselves yet, and since when. One that stays
    // silent must not keep the others waiting.
    let mut guests: VecDeque<(Handshake, Instant)> = VecDeque::new();
    let mut last_view = None;
    loop {
        for conn in listener.incoming() {
            if guests.len() == MAX_GUESTS {
                guests.pop_front();
            }
            guests.push_back((Handshake::as_host(conn, settings), Instant::now()));
        }
        for _ in 0..guests.len() {
            let Some((mut handshake, since)) = guests.pop_front() else {
                break;
            };
            match handshake.poll() {
                Ok(Some(_)) => return Ok(Some(handshake.finish())),
                Ok(None) if since.elapsed() < HANDSHAKE_TIMEOUT => {
                    guests.push_back((handshake, since));
                }
                Ok(None) => error = text::net_error(NetError::Unresponsive),
                Err(e) => error = text::net_error(e),
            }
        }
        let page = Panel::new(HOST_TITLE);
        // Nobody can choose what cannot be seen.
        let page = if render::has_way_back(console.terminal.size(), &ip) {
            page.item(false, "Back")
        } else {
            stays = true;
            page
        };
        let lobby = Lobby {
            ip: &ip,
            port,
            error: &error,
        };
        let screen = Screen::Lobby(lobby, page.at(stays));
        console.show_news(&screen, (stays, error.clone()), &mut last_view)?;
        // A friend has to be through before strangers have taken every place.
        let interval = if guests.is_empty() {
            CALM_POLL_INTERVAL
        } else {
            POLL_INTERVAL
        };
        let answer = console.listen(&page, &mut stays, interval)?;
        if let Some((KeyCode::Esc, _) | (KeyCode::Enter, false)) = answer {
            console.audio.play(Sfx::MenuBack);
            return Ok(None);
        }
    }
}

pub fn join(
    console: &mut Console,
    address: &mut Address,
    history: &mut History,
) -> io::Result<Exit> {
    loop {
        let Some(addr) = prompt::socket(console, JOIN_TITLE, address)? else {
            return Ok(Exit::VersusMenu);
        };
        // Otherwise the address may need a correction.
        if let Some((conn, rules)) = find_host(console, addr)? {
            return duel::run(console, conn, false, rules, history);
        }
    }
}

/// Connects to a host, as often as the player wants to try. Also returns the settings it wants to
/// play with.
fn find_host(
    console: &mut Console,
    addr: SocketAddr,
) -> io::Result<Option<(Connection, Settings)>> {
    loop {
        match connect(console, addr) {
            Ok(host) => return Ok(Some(host)),
            Err(Failure::Cancelled) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(None);
            }
            Err(Failure::Terminal(e)) => return Err(e),
            Err(Failure::Peer(e)) => {
                let page = failed(addr, e);
                if !console.choose(Screen::Panel, &page, &mut true, false)? {
                    console.audio.play(Sfx::MenuBack);
                    return Ok(None);
                }
                console.audio.play(Sfx::MenuSelect);
            }
        }
    }
}

/// Its items stand for whether to try again.
fn failed(addr: SocketAddr, error: NetError) -> Panel<bool> {
    let page = message(JOIN_TITLE, &["Cannot join"], Some(error));
    with_address(page, addr)
        .blank()
        .item(true, "Retry")
        .item(false, "Back")
}

fn connect(console: &mut Console, addr: SocketAddr) -> Result<(Connection, Settings), Failure> {
    let page = message(JOIN_TITLE, &["Connecting..."], None);
    let page = with_address(page, addr);
    let mut attempt = Connecting::to(addr);
    let conn = wait_for(
        console,
        &Screen::Panel(page.at(())),
        // The attempt gives up by itself, with a more specific error.
        Duration::MAX,
        || attempt.poll(),
    )?;

    let page = message(JOIN_TITLE, &["Connected!", "Starting..."], None);
    let mut handshake = Handshake::as_client(conn);
    let settings = wait_for(
        console,
        &Screen::Panel(page.at(())),
        HANDSHAKE_TIMEOUT,
        || handshake.poll(),
    )?;
    Ok((handshake.finish(), settings))
}

fn with_address<T: Copy + PartialEq>(page: Panel<T>, addr: SocketAddr) -> Panel<T> {
    page.blank()
        .pair("IP", &addr.ip().to_string())
        .pair("Port", &addr.port().to_string())
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use super::*;
    use crate::render::assert_tidy;

    #[test]
    fn every_error_has_room_beside_the_address() {
        let long = ([255, 255, 255, 255], 65535);
        // Even if everything else takes less room than the error.
        let short = ([10, 0, 0, 1], 1);
        for error in [
            NetError::Disconnected,
            NetError::Unresponsive,
            NetError::InvalidMessage,
            NetError::Outdated,
            NetError::PeerOutdated,
            NetError::Io(ErrorKind::ConnectionRefused),
            NetError::Io(ErrorKind::HostUnreachable),
            NetError::Io(ErrorKind::PermissionDenied),
            // Whatever nobody has thought of is called what the system calls it.
            NetError::Io(ErrorKind::ArgumentListTooLong),
        ] {
            for addr in [long, short] {
                assert_tidy(&Screen::Panel(failed(addr.into(), error).at(true)));
            }
        }
    }
}
