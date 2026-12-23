//! # Schema::Schema::Unified: one parse of the VS Code schema sources
//!
//! ## Contract
//!
//! - `Struct` carries the language-feature `Model` and the
//!   `extHost.protocol.ts` `Protocol` side by side.
//! - `Parse::Fn(<LanguageFeatures>, <ExtHost>, <VSCodeDts>, <Protocol>) ->
//!   Result<Struct, String>`: parses every VS Code schema source once and
//!   returns the combined document.
//! - `MUST` keep the `Model` and `Protocol` types identical to their owning
//!   modules so Policy and other generators consume the same facts.
//! - Refuses a missing or unparsable source through the owning module's
//!   `Result` (mechanism: `?`).
//!
//! ## Limits
//!
//! - Does not write files; callers decide which projections to persist.
//! - The protocol path is mandatory; a missing or unparsable protocol source is
//!   refused through `Protocol::Parse`.

use serde::{Deserialize, Serialize};

/// Combined schema model and protocol channels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Language-feature schema model.
	pub Model:super::Model,

	/// Parsed protocol channels and aliases.
	#[serde(default, rename = "protocol")]
	pub Protocol:super::Protocol::Protocol,
}

/// Parses the schema and protocol sources once.
pub mod Parse {
	use super::*;

	/// Parse language features, API methods, `vscode.d.ts` and the protocol
	/// file into one unified document.
	///
	/// # Errors
	///
	/// Returns the first source refusal from `Schema::Parse` or
	/// `Protocol::Parse`.
	pub fn Fn(
		LanguageFeatures:&std::path::Path,

		ExtHost:&std::path::Path,

		VSCodeDts:&std::path::Path,

		ProtocolPath:&std::path::Path,
	) -> Result<Struct, String> {
		let Model = crate::Schema::Parse::Fn_With_API(
			LanguageFeatures,
			ExtHost,
			VSCodeDts,
		)?;

		let Text = Hosted::File::Read::Fn(ProtocolPath).map_err(|Error| {
			format!("{}: {}", ProtocolPath.display(), Error)
		})?;

		Ok(Struct {
			Model,
			Protocol:crate::Schema::Protocol::Parse(&Text, ProtocolPath)?,
		})
	}
}
