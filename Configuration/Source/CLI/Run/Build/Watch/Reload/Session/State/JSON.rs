//! # CLI::Run::Build::Watch::Reload::Session::State::JSON: the state document
//!
//! ## Contract
//!
//! - `JSON(&self) -> String`: the JSON document `/_dev/state` returns.
//!
//! ## Limits
//!
//! - It renders the record as stored; it does not sort keys.

impl State {

	/// The JSON document `/_dev/state` returns.
	pub fn JSON(&self) -> String {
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

use super::SessionStateRow as State;
