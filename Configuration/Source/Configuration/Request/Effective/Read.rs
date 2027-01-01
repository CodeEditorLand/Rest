//! # Configuration::Request::Effective::Read: parse one JSON document
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Option<serde_json::Value>`: parses one document, or `None`
//!   when it cannot be read or parsed.
//!
//! ## Limits
//!
//! - It does not distinguish a read failure from a parse failure.

/// Parse one document, or `None` when it cannot be read.
pub(super) fn Fn(Path:&Path) -> Option<serde_json::Value> {

	let Scanned = Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
		"effective-request-json",

		Path,

		|Text| {
			serde_json::from_str::<serde_json::Value>(Text)
				.map_err(|Cause| Cause.to_string())
		},
	)
	.ok()?;

	match Scanned.as_ref() {
		Ok(Value) => Some(Value.clone()),

		Err(_) => None,
	}
}


#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn reads_large_json_and_returns_none_for_missing_or_malformed() {
		let Root = std::env::temp_dir().join(format!(
			"land-effective-read-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Large = Root.join("large.json");

		let Text = format!("{{\"Blob\":\"{}\"}}", "x".repeat(200_000));

		std::fs::write(&Large, Text).expect("large write");

		let Value = Fn(&Large).expect("large json parsed");

		assert_eq!(Value["Blob"].as_str().map(str::len), Some(200_000));

		assert!(Fn(&Root.join("missing.json")).is_none());

		let Malformed = Root.join("malformed.json");

		std::fs::write(&Malformed, b"{not json").expect("malformed write");

		assert!(Fn(&Malformed).is_none());

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;
