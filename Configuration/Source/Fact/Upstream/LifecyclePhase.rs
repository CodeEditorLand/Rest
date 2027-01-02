//! # Fact::Upstream::LifecyclePhase: VS Code's `LifecyclePhase` enum reflected as rows
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointer` (the upstream path), `Resolve` (a relative
//!   path against the current directory), `Enum` (the enum declaration a
//!   statement holds), `Rows` (one enum body as rows), `From` (a parsed program
//!   as rows) and `Write` (the JSON table).
//! - `Fn(<source path>) -> Result<Vec<Row>, String>`: reads the upstream file,
//!   parses it with OXC and reflects every member of the `LifecyclePhase` enum
//!   into `Common::LifecyclePhase::Row::Row`: `Name` (the enum member name),
//!   `Value` (its numeric value) and `Origin`
//!   (`vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`,
//!   the declaring file plus the enum member identity).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream enum member (mechanism: `Origin`).
//! - `MUST` keep declaration order (mechanism: iterate the enum body in source
//!   order).
//! - Refuses a non-numeric member by skipping it (mechanism: `Option`/
//!   `continue`), never by guessing; refuses an unreadable or unparsable file
//!   with `Err`.
//!
//! ## Limits
//!
//! - Reads only a top-level `LifecyclePhase` enum declaration with numeric
//!   initializers; computed or string-valued members are skipped.
//! - Runs as a side pass from `CLI::Run::Inspect::Fact::Fn` into the generated
//!   fact tree rather than through `Fact::Scan`.
//!
//! Because: Mountain's lifecycle phases are VS Code's `LifecyclePhase` values;
//! reflecting them keeps Mountain from hand-writing a second table.

pub mod Enum;

pub mod From;

pub mod Pointer;

pub mod Resolve;

pub mod Rows;

pub mod Write;

/// Reflect VS Code's `LifecyclePhase` enum into name/value/origin rows.
///
/// # Errors
///
/// Returns a message when the source file cannot be read or parsed.
pub fn Fn(
	Source: &Path,
) -> Result<Vec<Common::LifecyclePhase::Row::Row>, String> {
	let Source = Resolve::Fn(Source)?;

	let Text = Hosted::Scan::File::Text(&Source).map_err(|Cause| {
		format!("lifecycle phase {}: {Cause}", Source.display())
	})?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		Syntactic::TypeScript::Oxc::SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"lifecycle phase {}: parse failed",
			Source.display()
		));
	}

	Ok(From::Fn::Fn(&Parsed.program))
}

use std::path::Path;
