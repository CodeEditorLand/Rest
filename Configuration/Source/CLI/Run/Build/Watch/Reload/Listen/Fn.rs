//! # CLI::Run::Build::Watch::Reload::Listen::Fn: bind with no mounted tree
//!
//! ## Contract
//!
//! - `Fn(Port) -> anyhow::Result<Server>`: binds `127.0.0.1:Port` with an
//!   empty mount table (SSE + reload only, plain HTTP).
//!
//! ## Limits
//!
//! - Returns an error when `127.0.0.1:Port` cannot be bound.

use std::sync::{Arc, Mutex};

use super::Fn_Mounted;
use super::super::Session::Server::Struct as Server;
use super::super::Session::State::Struct as State;

/// Bind the endpoint with no mounted tree (SSE + reload only).
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound.
pub async fn Fn(Port:u16) -> anyhow::Result<Server> {
	Fn_Mounted::Fn(Port, Vec::new(), Arc::new(Mutex::new(State::default())))
		.await
}
