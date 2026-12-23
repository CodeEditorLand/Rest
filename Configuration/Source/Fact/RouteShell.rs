//! # Fact::RouteShell: the Sky shell variants mapped onto Wind's routes
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointer` (the Sky file), `CatalogPointer` (Wind's
//!   route catalog), `Resolve` (a relative path), `Catalog` (the catalog read),
//!   `Shapes` (its id-to-shell map), `Embedder` (the `Desktop` column), `Key`
//!   (a property key name), `Argument` (`Literal` and `Routes`), `Text` and
//!   `Boolean` (expression cells), `From` (a parsed program), `Rows` (a
//!   `ShellTable` object), `Row` (one `Row(...)` call) and `Write` (the JSON
//!   table).
//! - `Fn(<Sky path>) -> Result<Vec<Row>, String>`: reads the two upstream
//!   files, parses them with OXC and reflects every `ShellTable` row into
//!   `Common::RouteShell::Row::Row`: `Variant`, `Page`, `RouteID`, `Routes`,
//!   `Boot`, `PackName`, `Desktop` (the embedder derived from the route's
//!   `Shape.Shell`: `desktop` for `Electron`/`Tauri`, else `browser`) and
//!   `Origin` (`Element/Sky/Source/Shell/RouteShell.ts:<line>` of the declaring
//!   `Row(...)` call).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `ShellTable` entry (mechanism: `Origin`).
//! - `MUST` keep declaration order (mechanism: iterate the object properties in
//!   source order).
//! - Refuses a malformed row by skipping it (mechanism: `Option`/`continue`),
//!   never by guessing; refuses an unreadable or unparsable file with `Err`.
//!
//! ## Limits
//!
//! - Reads only top-level `ShellTable` and `RouteCatalog` object literals;
//!   spreads, computed keys and imported rows are not followed.
//! - `RouteShell.ts` lies outside Rest's pinned VS Code source scan, so this
//!   collector runs as a side pass from `CLI::Run::Fact::Fn`, not from
//!   `Fact::Scan`.
//!
//! Because: Sky owns the shell-to-route mapping and Wind owns the route shapes;
//! reflecting both keeps Rest from hand-writing a second table.

pub mod Argument {
	pub mod Literal;

	pub mod Routes;
}

pub mod Boolean;

pub mod Catalog;

pub mod CatalogPointer;

pub mod Embedder;

pub mod From;

pub mod Key;

pub mod Pointer;

pub mod Resolve;

pub mod Row;

pub mod Rows;

pub mod Shapes;

pub mod Text;

pub mod Write;

use std::path::Path;

/// Reflect Sky's `ShellTable` rows and Wind's route embedders.
pub fn Fn(Sky:&Path) -> Result<Vec<Common::RouteShell::Row::Row>, String> {
	let Sky = Resolve::Fn(Sky)?;

	let Text = std::fs::read_to_string(&Sky)
		.map_err(|Cause| format!("route shell {}: {Cause}", Sky.display()))?;

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn(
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
