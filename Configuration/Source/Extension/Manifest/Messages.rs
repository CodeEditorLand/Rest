//! # Extension::Manifest::Messages: flatten `package.nls.json`
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Map<String, Value>`: flattens `package.nls.json` into `key
//!   -> message`, accepting a string or a `{ "message": ... }` entry.
//!
//! ## Limits
//!
//! - A non-string, non-object entry is skipped.

/// Flatten `package.nls.json` into `key -> message`, accepting a string or a
/// `{ "message": ... }` entry.
pub(super) fn Fn(Source:&Value) -> Map<String, Value> {

	let mut Out = Map::new();

	match Source.as_object() {
		Some(Each) => {
			for (Key, Value) in Each {
				let Message = match Value {
					Value::String(Each) => Some(Each.clone()),

					Value::Object(Each) => {
						R!(Each |> Key("message") |> Texted |> Map(|Each| Each.to_string()))
					},

					_ => None,
				};

				match Message {
					Some(Message) => {
						Out.insert(Key.clone(), Value::String(Message));
					},

					None => {},
				}
			}
		},

		None => {},
	}

	Out
}

use serde_json::{Map, Value};
