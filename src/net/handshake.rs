use std::cmp::Ordering;

use super::protocol::PROTOCOL_VERSION;
use super::{Connection, NetError, NetMessage};
use crate::game::Settings;

const HELLO: NetMessage = NetMessage::Hello {
    version: PROTOCOL_VERSION,
};

/// What both sides say before the first match: they compare versions, then the host announces the
/// settings and the client confirms them.
pub struct Handshake {
    conn: Connection,
    /// Set for the host. The client has yet to learn the settings.
    settings: Option<Settings>,
    greeted: bool,
}

impl Handshake {
    pub fn as_host(mut conn: Connection, settings: Settings) -> Self {
        conn.send(&HELLO);
        Self {
            conn,
            settings: Some(settings),
            greeted: false,
        }
    }

    pub fn as_client(conn: Connection) -> Self {
        Self {
            conn,
            settings: None,
            greeted: false,
        }
    }

    /// The connection, for the match that follows.
    pub fn finish(self) -> Connection {
        self.conn
    }

    /// Returns the settings to play with once both sides are ready.
    pub fn poll(&mut self) -> Result<Option<Settings>, NetError> {
        self.advance().map_err(|error| match error {
            // Releases before 0.6.2 greet with the same version, but have other settings.
            NetError::InvalidMessage if self.greeted => NetError::PeerOutdated,
            error => error,
        })
    }

    fn advance(&mut self) -> Result<Option<Settings>, NetError> {
        while let Some(message) = self.conn.try_recv()? {
            match (message, self.settings) {
                (NetMessage::Hello { version }, settings) if !self.greeted => {
                    // The client returns the greeting in any case, so that both sides find out if
                    // their versions differ.
                    if settings.is_none() {
                        self.conn.send(&HELLO);
                    }
                    match version.cmp(&PROTOCOL_VERSION) {
                        Ordering::Less => return Err(NetError::PeerOutdated),
                        Ordering::Greater => return Err(NetError::Outdated),
                        Ordering::Equal => {}
                    }
                    self.greeted = true;
                    if let Some(settings) = settings {
                        self.conn.send(&NetMessage::LobbySettings(settings));
                    }
                }
                (NetMessage::Ready, Some(settings)) if self.greeted => return Ok(Some(settings)),
                (NetMessage::LobbySettings(settings), None) if self.greeted => {
                    self.conn.send(&NetMessage::Ready);
                    return Ok(Some(settings));
                }
                _ => return Err(NetError::InvalidMessage),
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::super::transport::tests::{eventually, pair, raw_pair};
    use super::*;

    #[test]
    fn both_sides_agree_on_the_settings_of_the_host() {
        let (host, client) = pair();
        let settings = Settings {
            level: 7,
            ..Settings::default()
        };
        let mut host = Handshake::as_host(host, settings);
        let mut client = Handshake::as_client(client);
        let (mut host_done, mut client_done) = (None, None);
        eventually(|| {
            // Once done, the next message would belong to the match.
            host_done = host_done.or_else(|| host.poll().unwrap());
            client_done = client_done.or_else(|| client.poll().unwrap());
            host_done.and(client_done)
        });
        assert_eq!((host_done, client_done), (Some(settings), Some(settings)));
    }

    #[test]
    fn anything_unexpected_ends_it() {
        let hello = r#"{"Hello":{"version":1}}"#;
        for (messages, error) in [
            (&[r#"{"Hello":{"version":9}}"#][..], NetError::Outdated),
            (&[r#"{"Hello":{"version":0}}"#], NetError::PeerOutdated),
            (&[r#""Ready""#], NetError::InvalidMessage),
            (&[hello, hello], NetError::PeerOutdated),
            (
                &[hello, r#"{"LobbySettings":{"srs_enabled":true}}"#],
                NetError::PeerOutdated,
            ),
            (&[hello, r#""Disconnect""#], NetError::Disconnected),
        ] {
            for is_host in [true, false] {
                let (conn, mut raw) = raw_pair();
                for message in messages {
                    let len = message.len() as u32;
                    raw.write_all(&len.to_be_bytes()).unwrap();
                    raw.write_all(message.as_bytes()).unwrap();
                }
                let mut handshake = if is_host {
                    Handshake::as_host(conn, Settings::default())
                } else {
                    Handshake::as_client(conn)
                };
                assert_eq!(eventually(|| handshake.poll().err()), error);
            }
        }
    }

    #[test]
    fn both_sides_find_out_that_their_versions_differ() {
        let (conn, raw) = raw_pair();
        let mut newer_host = Connection::new(raw).unwrap();
        newer_host.send(&NetMessage::Hello { version: 9 });
        let mut client = Handshake::as_client(conn);
        let error = eventually(|| client.poll().err());
        assert_eq!(error, NetError::Outdated);
        drop(client);
        let answer = eventually(|| newer_host.try_recv().unwrap());
        assert_eq!(answer, HELLO);
    }
}
