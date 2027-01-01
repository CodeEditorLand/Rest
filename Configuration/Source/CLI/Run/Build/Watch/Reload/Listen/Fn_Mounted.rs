//! # CLI::Run::Build::Watch::Reload::Listen::Fn_Mounted: bind and serve a mounted tree
//!
//! ## Contract
//!
//! - `Fn(Port, Mounts, State) -> anyhow::Result<Server>`: binds the endpoint
//!   and serves `Mounts` from disk over plain HTTP.
//!
//! ## Limits
//!
//! - Returns an error when `127.0.0.1:Port` cannot be bound.

/// Bind the endpoint and serve `Mounts` from disk over plain HTTP.
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound.
pub async fn Fn(
	Port: u16,

	Mounts: Vec<Mount_Entry>,

	State: Arc<Mutex<State>>,
) -> anyhow::Result<Server> {
	Bind::Fn(Port, Mounts, State, None).await
}

use std::sync::{Arc, Mutex};

use super::super::{
	HTTP::Bind,
	Session::{
		Server::SessionServer as Server,
		State::SessionStateRow as State,
	},
};
use crate::CLI::Run::Build::Watch::Mount::WatchMount as Mount_Entry;
