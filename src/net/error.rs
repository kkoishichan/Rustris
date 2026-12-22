use std::io;

/// Why there is no usable connection (any more).
///
/// There is deliberately no conversion into `io::Error`. Terminal failures end the program through
/// `?`; a peer that vanishes or misbehaves must not be able to do that, so every `NetError` has to
/// be handled where it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetError {
    Disconnected,
    /// The peer did not answer, or does not read what it is sent.
    Unresponsive,
    /// The peer sent something that does not belong here.
    InvalidMessage,
    /// The peer speaks a newer version of the protocol.
    Outdated,
    /// The peer speaks an older version of the protocol.
    PeerOutdated,
    Io(io::ErrorKind),
}

impl From<io::Error> for NetError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe
            | io::ErrorKind::NotConnected
            | io::ErrorKind::UnexpectedEof => Self::Disconnected,
            kind => Self::Io(kind),
        }
    }
}
