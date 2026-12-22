//! The connection to the opponent. Nothing in here waits for the network: what takes time
//! is polled by the caller.

mod client;
mod error;
mod handshake;
mod host;
mod protocol;
mod transport;

pub use client::Connecting;
pub use error::NetError;
pub use handshake::Handshake;
pub use host::{Listener, local_ip};
pub use protocol::{MatchOutcome, NetMessage};
pub use transport::Connection;

pub const DEFAULT_PORT: u16 = 21711;
