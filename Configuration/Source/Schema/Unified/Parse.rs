//! # Schema::Unified::Parse: schema and protocol sources parsed once into one unified document
//!
//! Parses the schema and protocol sources once.

/// Parse language features, API methods, `vscode.d.ts` and the protocol
/// file into one unified document.
///
/// # Errors
///
/// Returns the first source refusal from `Schema::Parse` or
/// `Protocol::Parse`.
pub fn Fn(
	LanguageFeatures: &std::path::Path,

	ExtHost: &std::path::Path,

	VSCodeDts: &std::path::Path,

	ProtocolPath: &std::path::Path,
) -> Result<SchemaUnified, String> {
	let Model = crate::Schema::Parse::Fn_With_API::Fn(
		LanguageFeatures,
		ExtHost,
		VSCodeDts,
	)?;

	let Text = R!((Hosted::File::Reads::Read::Fn(ProtocolPath)) |> Context(ProtocolPath.display()))?;

	Ok(SchemaUnified {
		Model,
		Protocol: crate::Schema::Protocol::Parse::Parse::Fn(
			&Text,
			ProtocolPath,
		)?,
	})
}

use serde::{Deserialize, Serialize};

use crate::Schema::Unified::SchemaUnified;
