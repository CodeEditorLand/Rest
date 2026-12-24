//! # CLI::Run::Build::Watch::Reload::Listen::Fn_Mounted_Tls: bind and serve over HTTPS
//!
//! ## Contract
//!
//! - `Fn(Port, Mounts, State, TlsDir) -> anyhow::Result<Server>`: binds the
//!   endpoint and serves `Mounts` from disk over HTTPS with the loopback
//!   certificate persisted in `TlsDir`.
//!
//! ## Limits
//!
//! - Returns an error when the port cannot be bound, the certificate cannot be
//!   generated/read, or the TLS config cannot be built.

use std::path::Path;
use std::sync::{Arc, Mutex};

use super::super::Http::Bind;
use super::super::Session::Server::Struct as Server;
use super::super::Session::State::Struct as State;
use super::super::Tls::Tls_Acceptor;
use crate::CLI::Run::Build::Watch::Mount::Struct as Mount_Entry;

/// Bind the endpoint and serve `Mounts` from disk over HTTPS with the
/// loopback certificate persisted in `TlsDir`.
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound, the certificate
/// cannot be generated/read, or the TLS config cannot be built.
pub async fn Fn(
	Port:u16,

	Mounts:Vec<Mount_Entry>,

	State:Arc<Mutex<State>>,

	TlsDir:&Path,
) -> anyhow::Result<Server> {
	Bind::Fn(Port, Mounts, State, Some(Tls_Acceptor::Fn(TlsDir)?)).await
}
