//! # Extension::Manifest::Resolve: replace `%key%` values
//!
//! ## Contract
//!
//! - `Fn(&mut Value, &Map<String, Value>)`: replaces `%key%` string values
//!   anywhere in the manifest tree.
//!
//! ## Limits
//!
//! - An unknown key or a non-string message is left unchanged.

/// Replace `%key%` string values anywhere in the manifest tree.
pub(super) fn Fn(Value:&mut Value, NLS:&Map<String, Value>) {

	match Value {
		Value::String(Each) => {
			match Each.strip_prefix('%').and_then(|Each| Each.strip_suffix('%'))

			{
				Some(Key) => {
					match NLS.get(Key).and_then(|Each| Each.as_str()) {
						Some(Message) => {
							*Each = Message.to_string();
						},

						None => {},
					}
				},

				None => {},
			}
		},

		Value::Array(Each) => {
			for Each in Each {
				Fn(Each, NLS);
			}
		},

		Value::Object(Each) => {
			for (_, Each) in Each {
				Fn(Each, NLS);
			}
		},

		_ => {},
	}
}

use serde_json::{Map, Value};
