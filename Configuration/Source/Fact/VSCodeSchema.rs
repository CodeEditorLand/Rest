//! # Fact::VSCodeSchema: VS Code's language-feature schema derived and written
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<usize, String>`: derives the VS Code schema model
//!   through `crate::Schema::Model_Fn` from the upstream `languageFeatures.ts`
//!   and `extHost.api.impl.ts` under the Editor root
//!   (`crate::Layout::Default::Fn().Dependency`), serializes the model as
//!   pretty JSON and writes `<Dir>/vscode-schema.json`; returns the number of
//!   files written (1).
//! - `MUST` compute the Editor root from
//!   `crate::Layout::Default::Fn().Dependency`
//!   (`../../Dependency/Microsoft/Dependency/Editor`), never from a hard-coded
//!   checkout path (mechanism: `Layout::Default`).
//! - `MUST` reuse the borrowed parser (`crate::Schema::Model_Fn`, the Rest
//!   parser, not `Store::Schema`) rather than re-deriving the model here
//!   (mechanism: one call into the Schema module).
//! - Refuses a parse failure or an unwritable directory/file as `Err` naming
//!   the path (mechanism: `Result`; the parser's messages already name the
//!   source file, and the write errors name the table path).
//!
//! ## Limits
//!
//! - The schema sources lie inside the pinned VS Code tree but outside
//!   `Fact::Scan`, so this collector runs as a side pass from
//!   `CLI::Run::Fact::Fn`, not from `Fact::Scan`.
//! - Writes only `vscode-schema.json`; it does not touch the existing fact
//!   tables or pins (`surfaces.json`, `proxies.json`, `schemas.json`, ...).
//! - Does not sort or validate the model; it is written as parsed.
//! - Creates the directory when absent.
//!
//! Because: Rest already owns the VS Code schema parser (`crate::Schema`), and
//! consumers read the generated fact tree; writing the borrowed model there
//! lets consumers read one derived schema instead of hand-writing a copy.

use std::path::{Path, PathBuf};

/// Derive the VS Code schema model and write it to `<Dir>/vscode-schema.json`.
///
/// # Errors
///
/// Returns a message naming the path when the upstream source cannot be
/// parsed, or when the directory or table file cannot be written.
pub fn Fn(Dir:&Path) -> Result<usize, String> {
	let Editor = PathBuf::from(crate::Layout::Default::Fn().Dependency);

	let Features =
		Editor.join("src/vs/editor/common/services/languageFeatures.ts");

	let ExtHost =
		Editor.join("src/vs/workbench/api/common/extHost.api.impl.ts");

	let Model = crate::Schema::Model_Fn(&Features, &ExtHost)
		.map_err(|Cause| format!("vscode schema: {Cause}"))?;

	let Out = Dir.join("vscode-schema.json");

	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	std::fs::write(
		&Out,
		serde_json::to_string_pretty(&Model).map_err(|Cause| {
			format!("vscode schema {}: {Cause}", Out.display())
		})?,
	)
	.map_err(|Cause| format!("fact tree write {}: {Cause}", Out.display()))?;

	Ok(1)
}
