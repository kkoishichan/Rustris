use std::io::{self, Read, Write};
use std::iter;
use std::net::TcpStream;

use super::{NetError, NetMessage};

/// Several times the length of a board, which is the longest message. Reading more than that would only
/// keep the processor busy.
const MAX_MESSAGE_LEN: usize = 4 * 1024;
/// Unsent bytes at which a peer is considered gone. At a few kilobytes per second this is minutes
/// of a peer that keeps the connection open without reading from it.
const MAX_BACKLOG: usize = 256 * 1024;
/// A peer that never stops talking must not keep the game from doing anything else.
const MAX_MESSAGES_AT_ONCE: usize = 64;

/// A non-blocking message stream. Each message is a big-endian `u32` length and that many bytes
/// of JSON.
pub struct Connection {
    stream: TcpStream,
    inbox: Vec<u8>,
    outbox: Vec<u8>,
    /// Why sending failed, until the receiving side reports it.
    send_error: Option<NetError>,
}

impl Connection {
    pub fn new(stream: TcpStream) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        // Attacks are tiny messages; Nagle's algorithm would hold them back.
        stream.set_nodelay(true)?;
        Ok(Self {
            stream,
            inbox: Vec::new(),
            outbox: Vec::new(),
            send_error: None,
        })
    }

    /// Queues a message and sends as much as the socket takes right now; `try_recv` sends the rest.
    ///
    /// There is nothing to handle here if that fails: the peer may have said something important
    /// before it went away, so `try_recv` first hands out what arrived and then reports the error.
    pub fn send(&mut self, message: &NetMessage) {
        let start = self.outbox.len();
        self.outbox.extend([0; 4]);
        serde_json::to_writer(&mut self.outbox, message).expect("messages are plain data");
        let len = (self.outbox.len() - start - 4) as u32;
        self.outbox[start..start + 4].copy_from_slice(&len.to_be_bytes());
        self.flush();
    }

    fn flush(&mut self) {
        if self.send_error.is_some() {
            self.outbox.clear();
            return;
        }
        while !self.outbox.is_empty() {
            match self.stream.write(&self.outbox) {
                Ok(0) => self.send_error = Some(NetError::Disconnected),
                Ok(sent) => {
                    self.outbox.drain(..sent);
                    continue;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if self.outbox.len() > MAX_BACKLOG {
                        self.send_error = Some(NetError::Unresponsive);
                    }
                }
                Err(e) => self.send_error = Some(e.into()),
            }
            return;
        }
    }

    /// Returns the next message, or `None` if no complete one has arrived yet. A goodbye from the
    /// peer is reported like a closed connection.
    pub fn try_recv(&mut self) -> Result<Option<NetMessage>, NetError> {
        self.flush();
        loop {
            // Buffered messages come first. That keeps the inbox small when messages arrive faster
            // than they are handled, and delivers what a peer said before it disconnected.
            match self.next_buffered()? {
                Some(NetMessage::Disconnect) => return Err(NetError::Disconnected),
                Some(message) => return Ok(Some(message)),
                None => {}
            }
            let mut chunk = [0; 4096];
            match self.stream.read(&mut chunk) {
                Ok(0) => return Err(NetError::Disconnected),
                Ok(received) => self.inbox.extend_from_slice(&chunk[..received]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    return self.send_error.map_or(Ok(None), Err);
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// The messages that have arrived, up to a limit.
    pub fn incoming(&mut self) -> impl Iterator<Item = Result<NetMessage, NetError>> {
        iter::from_fn(|| self.try_recv().transpose()).take(MAX_MESSAGES_AT_ONCE)
    }

    fn next_buffered(&mut self) -> Result<Option<NetMessage>, NetError> {
        let Some((header, rest)) = self.inbox.split_first_chunk::<4>() else {
            return Ok(None);
        };
        let len = u32::from_be_bytes(*header) as usize;
        if len > MAX_MESSAGE_LEN {
            return Err(NetError::InvalidMessage);
        }
        let Some(payload) = rest.get(..len) else {
            return Ok(None);
        };
        let message: NetMessage =
            serde_json::from_slice(payload).map_err(|_| NetError::InvalidMessage)?;
        self.inbox.drain(..4 + len);
        Ok(Some(message.sanitized()))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::net::{Ipv4Addr, TcpListener};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;
    use crate::game::BoardSnapshot;

    /// Both ends of a connection over the loopback interface, one of them raw.
    pub fn raw_pair() -> (Connection, TcpStream) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let raw = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        raw.set_nodelay(true).unwrap();
        let (stream, _) = listener.accept().unwrap();
        (Connection::new(stream).unwrap(), raw)
    }

    pub fn pair() -> (Connection, Connection) {
        let (one, raw) = raw_pair();
        (one, Connection::new(raw).unwrap())
    }

    /// Waits for something that takes a moment to get through the network stack.
    pub fn eventually<T>(mut attempt: impl FnMut() -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(value) = attempt() {
                return value;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "timed out");
            thread::sleep(Duration::from_millis(1));
        }
    }

    fn receive(conn: &mut Connection) -> Result<NetMessage, NetError> {
        eventually(|| conn.try_recv().transpose())
    }

    fn frame(json: &str) -> Vec<u8> {
        let mut frame = (json.len() as u32).to_be_bytes().to_vec();
        frame.extend(json.as_bytes());
        frame
    }

    #[test]
    fn messages_arrive_in_order() {
        let (mut one, mut two) = pair();
        for count in 0..200 {
            one.send(&NetMessage::Countdown(count));
        }
        for count in 0..200 {
            assert_eq!(receive(&mut two), Ok(NetMessage::Countdown(count)));
        }
        assert_eq!(two.try_recv(), Ok(None));
    }

    #[test]
    fn a_message_may_arrive_in_pieces() {
        let (mut conn, mut raw) = raw_pair();
        let bytes = [frame("\"Ready\""), frame("\"GameStart\"")].concat();
        for byte in &bytes[..bytes.len() - 1] {
            raw.write_all(&[*byte]).unwrap();
        }
        assert_eq!(receive(&mut conn), Ok(NetMessage::Ready));
        thread::sleep(Duration::from_millis(20));
        assert_eq!(conn.try_recv(), Ok(None));
        raw.write_all(&bytes[bytes.len() - 1..]).unwrap();
        assert_eq!(receive(&mut conn), Ok(NetMessage::GameStart));
    }

    // Windows forgets what has arrived as soon as sending fails.
    #[cfg(not(windows))]
    #[test]
    fn last_words_are_heard() {
        let (mut conn, mut raw) = raw_pair();
        raw.write_all(&frame("\"PlayerDead\"")).unwrap();
        drop(raw);
        // The connection is broken in both directions, but that must not hide the message.
        for _ in 0..50 {
            conn.send(&NetMessage::Ready);
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(receive(&mut conn), Ok(NetMessage::PlayerDead));
        assert_eq!(receive(&mut conn), Err(NetError::Disconnected));
        assert_eq!(receive(&mut conn), Err(NetError::Disconnected));
    }

    #[test]
    fn a_goodbye_ends_the_connection() {
        let (mut one, mut two) = pair();
        one.send(&NetMessage::Disconnect);
        assert_eq!(receive(&mut two), Err(NetError::Disconnected));
    }

    #[test]
    fn nonsense_is_an_error() {
        for bytes in [
            &u32::MAX.to_be_bytes()[..],
            b"GET / HTTP/1.1\r\n\r\n",
            &frame("\"Unknown\""),
            &frame("{"),
            &frame(""),
            &frame("{\"Countdown\":-1}"),
            &frame("\"\u{1b}[2J\u{e9}\""),
        ] {
            let (mut conn, mut raw) = raw_pair();
            raw.write_all(bytes).unwrap();
            assert_eq!(receive(&mut conn), Err(NetError::InvalidMessage));
        }
    }

    #[test]
    fn nothing_is_much_longer_than_a_board() {
        let board = NetMessage::BoardState(BoardSnapshot {
            board: vec![u8::MAX; 200],
            ..BoardSnapshot::default()
        });
        let (mut one, mut two) = pair();
        one.send(&board);
        assert_eq!(receive(&mut two), Ok(board));

        let (mut conn, mut raw) = raw_pair();
        raw.write_all(&frame(&format!("\"Ready\"{}", " ".repeat(5000))))
            .unwrap();
        assert_eq!(receive(&mut conn), Err(NetError::InvalidMessage));
    }

    #[test]
    fn a_flood_comes_in_portions() {
        let (mut conn, mut raw) = raw_pair();
        raw.write_all(&frame("\"Ready\"").repeat(1000)).unwrap();
        thread::sleep(Duration::from_millis(50));
        assert_eq!(conn.incoming().count(), MAX_MESSAGES_AT_ONCE);
        assert!(conn.inbox.len() < MAX_MESSAGE_LEN + 4096);
    }

    #[test]
    fn a_peer_that_does_not_read_is_given_up() {
        let (mut conn, raw) = raw_pair();
        let long = NetMessage::BoardState(BoardSnapshot {
            board: vec![8; 200],
            ..BoardSnapshot::default()
        });
        let error = eventually(|| {
            for _ in 0..1000 {
                conn.send(&long);
            }
            conn.try_recv().err()
        });
        assert_eq!(error, NetError::Unresponsive);
        assert!(conn.outbox.len() < 2 * MAX_BACKLOG);
        drop(raw);
    }
}
