//! # Fact::Upstream::RouteShell::Fn: reflect Sky's shell table and Wind's embedders
//!
//! ## Contract
//!
//! - `Fn(<Sky path>) -> Result<Vec<Row>, String>`: reads the two upstream
//!   files, parses them with OXC and reflects every `ShellTable` row into
//!   `Common::RouteShell::Row::Row`.
//! - `MUST` keep declaration order; refuses an unreadable or unparsable file
//!   with `Err`.
//!
//! ## Limits
//!
//! - Reads only top-level `ShellTable` and `RouteCatalog` object literals.

/// Reflect Sky's `ShellTable` rows and Wind's route embedders.
pub fn Fn(Sky:&Path) -> Result<Vec<Common::RouteShell::Row::Row>, String> {
	let Sky = Resolve::Fn(Sky)?;

	let Text = std::fs::read_to_string(&Sky)
		.map_err(|Cause| format!("route shell {}: {Cause}", Sky.display()))?;

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!("route shell {}: parse failed", Sky.display()));
	}

	let Catalog = Catalog::Fn(&Sky)?;

	Ok(From::Fn(&Text, &Parsed.program, Pointer::Const, &Catalog))
}

use std::path::Path;

use super::Record::From;
use super::Source::Catalog;
use super::Source::Pointer;
use super::Source::Resolve;
