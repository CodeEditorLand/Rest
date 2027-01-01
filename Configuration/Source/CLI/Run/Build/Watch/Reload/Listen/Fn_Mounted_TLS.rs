//! # CLI::Run::Build::Watch::Reload::Listen::Fn_Mounted_TLS: bind and serve over HTTPS
//!
//! ## Contract
//!
//! - `Fn(Port, Mounts, State, TLSDir) -> anyhow::Result<Server>`: binds the
//!   endpoint and serves `Mounts` from disk over HTTPS with the loopback
//!   certificate persisted in `TLSDir`.
//!
//! ## Limits
//!
//! - Returns an error when the port cannot be bound, the certificate cannot be
//!   generated/read, or the TLS config cannot be built.

/// Bind the endpoint and serve `Mounts` from disk over HTTPS with the
/// loopback certificate persisted in `TLSDir`.
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound, the certificate
/// cannot be generated/read, or the TLS config cannot be built.
pub async fn Fn(
	Port: u16,

	Mounts: Vec<Mount_Entry>,

	State: Arc<Mutex<State>>,

	TLSDir: &Path,
) -> anyhow::Result<Server> {
	Bind::Fn(Port, Mounts, State, Some(TLS_Acceptor::Fn(TLSDir)?)).await
}

use std::{
	path::Path,
	sync::{Arc, Mutex},
};

use super::super::{
	HTTP::Bind,
	Session::{
		Server::SessionServer as Server,
		State::SessionStateRow as State,
	},
	TLS::TLS_Acceptor,
};
use crate::CLI::Run::Build::Watch::Mount::WatchMount as Mount_Entry;
