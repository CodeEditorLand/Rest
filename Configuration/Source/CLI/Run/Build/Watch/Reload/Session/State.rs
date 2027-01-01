//! # CLI::Run::Build::Watch::Reload::Session::State: the dev-session record
//!
//! ## Contract
//!
//! - `SessionStateRow`: the shared dev-session record (`Root`, `Payload`,
//!   `Packages`, `Last`, `Error`, `Reloads`) served at `/_dev/state`.
//!
//! ## Limits
//!
//! - `JSON` renders the record; the server owns updates.

pub mod JSON;

/// The dev-session record served at `/_dev/state`.
#[derive(Clone, Default)]
pub struct SessionStateRow {
	/// The Land root the session watches.
	pub Root: String,

	/// The live payload directory (`RestPayloadDir`).
	pub Payload: String,

	/// The number of turbo packages watched.
	pub Packages: usize,

	/// The last successful action.
	pub Last: String,

	/// The last failed action, when the last batch failed.
	pub Error: Option<String>,

	/// How many reloads were broadcast.
	pub Reloads: u64,
}
