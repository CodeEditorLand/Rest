//! # CLI::Run::Build::Watch::Reload::Session::Server::Record: update the session record
//!
//! ## Contract
//!
//! - `Record(&self, <Last>, <Error>)`: updates the session record after an
//!   action.
//!
//! ## Limits
//!
//! - Lock poisoning is ignored; the record is left unchanged.

impl Server {
	/// Update the session record after an action.
	pub fn Record(&self, Last: &str, Error: Option<String>) {
		if let Ok(mut State) = self.State.lock() {
			State.Last = Last.to_string();

			State.Error = Error;
		}
	}
}

use super::SessionServer as Server;
