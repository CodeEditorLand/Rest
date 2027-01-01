//! # NLS::Extract::Contract::Key::To_JSON: render the key as metadata JSON
//!
//! ## Contract
//!
//! - `To_JSON(&self) -> serde_json::Value`: the key as the metadata document
//!   renders it: a string, or an info object with its comment.
//!
//! ## Limits
//!
//! - A comment is emitted only when present.

impl ContractKeyEnum {
	/// The key as the metadata document renders it: a string, or an info
	/// object with its comment.
	pub fn To_JSON(&self) -> serde_json::Value {
		match self {
			ContractKeyEnum::Name(Each) => {
				serde_json::Value::String(Each.clone())
			},

			ContractKeyEnum::Info { Key, Comment } => {
				let mut Item = serde_json::Map::new();

				Item.insert(
					"key".to_string(),
					serde_json::Value::String(Key.clone()),
				);

				if let Some(Comment) = Comment {
					Item.insert(
						"comment".to_string(),
						serde_json::Value::Array(
							Comment
								.iter()
								.map(|Each| {
									serde_json::Value::String(Each.clone())
								})
								.collect(),
						),
					);
				}

				serde_json::Value::Object(Item)
			},
		}
	}
}

use super::ContractKeyEnum;
