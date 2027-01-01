//! # CLI::Run::Build::Watch::Reload::Session::Server: the live dev server
//!
//! ## Contract
//!
//! - `SessionServer`: the bound loopback endpoint - `Port` (the bound port),
//!   `Sender`, `Mounts`, `State` and `TLS` (whether it speaks HTTPS).
//!
//! ## Limits
//!
//! - `URL`, `Broadcast`, `Record` and `Mounts` live in child modules.

pub mod Broadcast;

pub mod Mounts;

pub mod Record;

pub mod URL;

/// The live dev server.
pub struct SessionServer {
	/// The bound port (the requested port, or the OS-chosen one for `0`).
	pub Port: u16,

	pub(crate) Sender: broadcast::Sender<()>,

	pub(crate) Mounts: Arc<Vec<Mount_Entry>>,

	pub(crate) State: Arc<Mutex<State>>,

	/// Whether the listener speaks HTTPS.
	pub TLS: bool,
}

use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;

use super::State::SessionStateRow as State;
use crate::CLI::Run::Build::Watch::Mount::WatchMount as Mount_Entry;
