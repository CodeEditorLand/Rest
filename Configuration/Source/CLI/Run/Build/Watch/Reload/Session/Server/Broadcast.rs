//! # CLI::Run::Build::Watch::Reload::Session::Server::Broadcast: send one reload
//!
//! ## Contract
//!
//! - `Broadcast(&self)`: sends one reload to every connected client and counts
//!   it in `State.Reloads`.
//!
//! ## Limits
//!
//! - It ignores send errors (no connected clients) and lock poisoning.

impl Server {

	/// Send one reload to every connected client and count it.
	pub fn Broadcast(&self) {
		let _ = self.Sender.send(());

		if let Ok(mut State) = self.State.lock() {
			State.Reloads += 1;
		}
	}
}

use super::SessionServer as Server;
