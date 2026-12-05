//! Connection pool for the Roland V-1-4K Stream Deck plugin.
//!
//! One TCP connection per `(host, port, password)`; the pool logs in, polls the
//! switcher and executes key/dial commands. The plugin subscribes to
//! [`PoolEvent`] to update key images, dial feedback and the property inspector.

pub mod config;
pub mod pool;
pub mod status;

pub use config::EndpointKey;
pub use pool::{Pool, PoolEvent, Work};
pub use status::ConnectionStatus;
