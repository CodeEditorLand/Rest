//! # CLI::Run::Build::Watch::Reload::Session::State::Json: the state document
//!
//! ## Contract
//!
//! - `Json(&self) -> String`: the JSON document `/_dev/state` returns.
//!
//! ## Limits
//!
//! - It renders the record as stored; it does not sort keys.

use super::Struct as State;

impl State {
	/// The JSON document `/_dev/state` returns.
	pub fn Json(&self) -> String {
		serde_json::json!({
			"error": self.Error,
			"last": self.Last,
			"packages": self.Packages,
			"payload": self.Payload,
			"reloads": self.Reloads,
			"root": self.Root,
		})
		.to_string()
	}
}
