//! # CLI::Run::Build::Watch::Reload::Session::Server::Mounts: the mounted table
//!
//! ## Contract
//!
//! - `Mounts(&self) -> &[Mount::WatchMount]`: the mounted table, for
//!   diagnostics.
//!
//! ## Limits
//!
//! - It borrows the table; the caller cannot mutate it.

impl Server {
	/// The mounted table (for diagnostics).
	pub fn Mounts(&self) -> &[Mount_Entry] { &self.Mounts }
}

use super::SessionServer as Server;
use crate::CLI::Run::Build::Watch::Mount::WatchMount as Mount_Entry;
