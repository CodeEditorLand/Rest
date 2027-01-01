//! # Schema::Unified: one parse of the VS Code schema sources
//!
//! ## Contract
//!
//! - `SchemaUnified` carries the language-feature `Model` and the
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

/// Parses the schema and protocol sources once.
#[path = "Unified/Parse.rs"]
pub mod Parse;

/// Combined schema model and protocol channels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaUnified {
	/// Language-feature schema model.
	pub Model: crate::Schema::Shape::Model::ShapeModelRow,

	/// Parsed protocol channels and aliases.
	#[serde(default, rename = "protocol")]
	pub Protocol: crate::Schema::Protocol::SchemaProtocolRow,
}

use serde::{Deserialize, Serialize};
