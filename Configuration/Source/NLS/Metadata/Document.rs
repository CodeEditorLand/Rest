//! # NLS::Metadata::Document: render VS Code's metadata document
//!
//! ## Contract
//!
//! - `Document(Modules: &[Extract::Module]) -> serde_json::Value`: renders VS
//!   Code's core `nls.metadata.json` document - `{ "keys": { moduleId: [key | {
//!   "key": ..., "comment": [...] }] }, "messages": { moduleId: [message] } }`.
//!
//! ## Limits
//!
//! - `Document`'s `keys` and `messages` objects follow `serde_json::Map` key
//!   order.
//! - An info-object key follows `serde_json::Map` field order; JSON object
//!   order is not significant.

/// Render modules as VS Code's core `nls.metadata.json` document.
pub fn Fn(Modules:&[Module]) -> serde_json::Value {

	let mut Keys = serde_json::Map::new();

	let mut Messages = serde_json::Map::new();

	for Each in Modules {
		Keys.insert(
			Each.ModuleID.clone(),

			serde_json::Value::Array(
				Each.Keys.iter().map(|Key| Key.To_JSON()).collect(),
			),
		);

		Messages.insert(
			Each.ModuleID.clone(),

			serde_json::Value::Array(
				Each.Messages
					.iter()
					.map(|Message| serde_json::Value::String(Message.clone()))
					.collect(),
			),
		);
	}

	let mut Document = serde_json::Map::new();

	Document.insert("keys".to_string(), serde_json::Value::Object(Keys));

	Document
		.insert("messages".to_string(), serde_json::Value::Object(Messages));

	serde_json::Value::Object(Document)
}

use crate::NLS::Extract::Contract::Module::ContractModuleRow as Module;
