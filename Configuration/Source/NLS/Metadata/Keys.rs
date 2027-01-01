//! # NLS::Metadata::Keys: render VS Code's keys document
//!
//! ## Contract
//!
//! - `Keys(Modules: &[Extract::Module]) -> serde_json::Value`: renders VS
//!   Code's `nls.keys.json` document - `[[moduleId, [key, ...]], ...]`.
//!
//! ## Limits
//!
//! - It keeps the module order as an array.

/// Render modules as VS Code's `nls.keys.json` document.
pub fn Fn(Modules:&[Module]) -> serde_json::Value {

	serde_json::Value::Array(
		Modules
			.iter()
			.map(|Each| {
				serde_json::Value::Array(vec![
					serde_json::Value::String(Each.ModuleID.clone()),

					serde_json::Value::Array(
						Each.Keys
							.iter()
							.map(|Key| {
								serde_json::Value::String(
									Key.As_str().to_string(),
								)
							})
							.collect(),
					),
				])
			})
			.collect(),
	)
}

use crate::NLS::Extract::Contract::Module::ContractModuleRow as Module;
