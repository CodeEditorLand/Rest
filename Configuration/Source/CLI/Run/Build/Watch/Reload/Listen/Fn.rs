//! # CLI::Run::Build::Watch::Reload::Listen::Fn: bind with no mounted tree
//!
//! ## Contract
//!
//! - `Fn(Port) -> anyhow::Result<Server>`: binds `127.0.0.1:Port` with an empty
//!   mount table (SSE + reload only, plain HTTP).
//!
//! ## Limits
//!
//! - Returns an error when `127.0.0.1:Port` cannot be bound.

/// Bind the endpoint with no mounted tree (SSE + reload only).
///
/// # Errors
///
/// Returns an error when `127.0.0.1:Port` cannot be bound.
pub async fn Fn(Port: u16) -> anyhow::Result<Server> {
	Fn_Mounted::Fn(Port, Vec::new(), Arc::new(Mutex::new(State::default())))
		.await
}

use std::sync::{Arc, Mutex};

use super::{
	super::Session::{
		Server::SessionServer as Server,
		State::SessionStateRow as State,
	},
	Fn_Mounted,
};
