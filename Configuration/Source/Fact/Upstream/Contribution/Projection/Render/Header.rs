//! # Fact::Upstream::Contribution::Projection::Render::Header: the generated provenance and contract header
//!
//! ## Contract
//!
//! - `Fn(&str, &Model::Struct) -> String`: renders the provenance line,
//!   language, schema, digest, generator, regenerate command, contract notes
//!   and finding counts for one generated artifact. The Rust artifact also
//!   carries a `// # Generated::ContributionRegistry: ...` title because the
//!   file is `include!`d into Mountain; the TypeScript artifact does not.
//!
//! ## Limits
//!
//! - Comment lines only; findings are counted, not embedded as row data.

/// Render the provenance and contract header comment lines.
pub(super) fn Fn(Language: &str, Model: &Model::Struct) -> String {
	let Producer = format!(
		"Rest Fact from {} (Store::Upstream::Contribution* rows and command, menu, keybinding and route rows)",
		Constant::Source_Path::Const
	);

	let mut Lines: Vec<String> = vec![
		Hosted::Provenance::Line::Fn(&Producer),

		format!("// Language: {Language}"),

		format!("// Schema: {}", Model.Schema),

		format!("// Digest: {}", Model.Digest),

		format!("// Generator: {}", Constant::Derived_Provenance::Const),

		String::from("// Regenerate: cargo run -q -p Rest -- Inspect Fact"),

		String::from("//"),

		String::from("// ## Contract"),

		String::from("//"),

		String::from("// - One typed projection of commands, menus, keybindings, when-clauses, configuration, views and activation events."),

		String::from("// - `DIGEST` hashes the canonical typed rows; a drift check compares rendered bytes with this file."),

		String::from("// - `MUST NOT` be edited by hand."),

		String::from("//"),

		String::from("// ## Limits"),

		String::from("//"),

		format!(
			"// - Findings: {} warnings, {} errors (not embedded as row data).",

			Model.Findings.iter().filter(|Each| Each.Severity == "Warning").count(),

			Model.Findings.iter().filter(|Each| Each.Severity == "Error").count()
		),

		String::new(),
	];

	if Language == "Rust" {
		Lines.insert(
			1,

			String::from("// # Generated::ContributionRegistry: the derived contribution registry"),
		);
	}

	Lines.join("\n")
}

use super::super::{Constant, Model};
