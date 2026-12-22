use std::collections::VecDeque;
use std::io;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::prompt::{self, Address};
use super::{Exit, Failure, POLL_INTERVAL, duel, message, wait_for};
use crate::audio::Sfx;
use crate::game::{Handling, Settings};
use crate::net::{self, Connecting, Connection, Handshake, Listener, NetError};
use crate::render::Panel;
use crate::ui::console::Console;

const HOST_TITLE: &str = "HOST GAME";
const JOIN_TITLE: &str = "JOIN GAME";
/// How long a peer may take to introduce itself. Anything can connect to an open port.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// How many may do so at the same time. Beyond that, the one who has taken longest has to go.
const MAX_GUESTS: usize = 16;

pub fn host(console: &mut Console, address: &mut Address, handling: Handling) -> io::Result<Exit> {
    // Versus is always played by the default rules.
    let rules = Settings::default();
    loop {
        let port = match prompt::port(console, HOST_TITLE, address)? {
            Ok(port) => port,
            Err(exit) => return Ok(exit),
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
            return duel::run(console, conn, true, &Settings { handling, ..rules });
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
    let address = net::local_ip().map_or("unknown".to_string(), |ip| ip.to_string());
    let port = port.to_string();
    let mut error = None;
    // Those that have connected but not introduced themselves yet, and since when. One that stays
    // silent must not keep the others waiting.
    let mut guests: VecDeque<(Handshake, Instant)> = VecDeque::new();
    loop {
        if let Some(conn) = listener.accept() {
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
                Ok(None) => error = Some(NetError::Unresponsive),
                Err(e) => error = Some(e),
            }
        }
        // There is nothing to select. Otherwise Enter, pressed once too often on the page before,
        // would end the wait.
        let page = message(HOST_TITLE, &["Waiting for player"], error)
            .blank()
            .pair("IP", &address)
            .pair("Port", &port)
            .blank()
            .muted("Nobody can join?")
            .muted("Open this port")
            .muted("in your firewall")
            .keys("Esc Back");
        if let Some((KeyCode::Esc, ())) = console.poll(&page, &mut (), POLL_INTERVAL)? {
            console.audio.play(Sfx::MenuBack);
            return Ok(None);
        }
    }
}

pub fn join(console: &mut Console, address: &mut Address, handling: Handling) -> io::Result<Exit> {
    loop {
        let addr = match prompt::socket(console, JOIN_TITLE, address)? {
            Ok(addr) => addr,
            Err(exit) => return Ok(exit),
        };
        // Otherwise the address may need a correction.
        if let Some((conn, rules)) = find_host(console, addr)? {
            console.audio.play(Sfx::MenuSelect);
            return duel::run(console, conn, false, &Settings { handling, ..rules });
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
            Err(Failure::Cancelled) => return Ok(None),
            Err(Failure::Terminal(e)) => return Err(e),
            Err(Failure::Peer(e)) => {
                let page = message(JOIN_TITLE, &["Cannot join"], Some(e));
                let page = with_address(page, addr)
                    .blank()
                    .item(true, "Retry")
                    .item(false, "Back")
                    .menu_keys("Esc Back");
                if !console.choose(&page, &mut true, false)? {
                    console.audio.play(Sfx::MenuBack);
                    return Ok(None);
                }
                console.audio.play(Sfx::MenuSelect);
            }
        }
    }
}

fn connect(console: &mut Console, addr: SocketAddr) -> Result<(Connection, Settings), Failure> {
    let page = message(JOIN_TITLE, &["Connecting..."], None).keys("Esc Cancel");
    console.show(&with_address(page, addr), ())?;
    let mut attempt = Connecting::to(addr);
    // The attempt gives up by itself, with a more specific error.
    let conn = wait_for(&mut console.terminal, Duration::MAX, || attempt.poll())?;

    let page = message(JOIN_TITLE, &["Connected!", "Starting..."], None).keys("Esc Cancel");
    console.show(&page, ())?;
    let mut handshake = Handshake::as_client(conn);
    let settings = wait_for(&mut console.terminal, HANDSHAKE_TIMEOUT, || {
        handshake.poll()
    })?;
    Ok((handshake.finish(), settings))
}

fn with_address<T: Copy + PartialEq>(page: Panel<T>, addr: SocketAddr) -> Panel<T> {
    page.blank()
        .pair("IP", &addr.ip().to_string())
        .pair("Port", &addr.port().to_string())
}
