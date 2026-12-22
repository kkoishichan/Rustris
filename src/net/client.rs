use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use super::{Connection, NetError};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// A connection attempt. The system call for it can block for seconds, so it gets its own thread.
pub struct Connecting(Receiver<Result<Connection, NetError>>);

impl Connecting {
    pub fn to(addr: SocketAddr) -> Self {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let result = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)
                .and_then(Connection::new)
                .map_err(|e| NetError::Io(e.kind()));
            // Nobody listens any more if the player has quit.
            let _ = sender.send(result);
        });
        Self(receiver)
    }

    /// Returns the connection once it is established.
    pub fn poll(&mut self) -> Result<Option<Connection>, NetError> {
        match self.0.try_recv() {
            Ok(result) => result.map(Some),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(NetError::Disconnected),
        }
    }
}
