//! # Fact::Upstream::RouteShell::Catalog: Wind's route catalog read from the tree
//!
//! ## Contract
//!
//! - `Fn(<Sky>) -> Result<BBTreeMap<String, String>, String>`: finds Wind's
//!   route catalog above the Sky file, parses it with OXC and returns the
//!   `RouteID -> Shape.Shell` map through `Shapes::Fn`.
//! - Refuses a missing catalog, an unreadable file or a parse error with `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Searches the Sky file's ancestors only; a catalog elsewhere is not found.
//! - Reads the first ancestor that holds the pointer path.

/// Find and parse Wind's route catalog above the Sky file.
pub fn Fn(Sky:&Path) -> Result<BBTreeMap<String, String>, String> {
	let Catalog = Sky
		.ancestors()
		.map(|Each| Each.join(super::CatalogPointer::Const))
		.find(|Each| Each.is_file())
		.ok_or_else(|| {
			format!("route catalog not found above {}", Sky.display())
		})?;

	let Text = Hosted::Scan::File::Text(&Catalog).map_err(|Cause| {
		format!("route catalog {}: {Cause}", Catalog.display())
	})?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		Syntactic::TypeScript::Oxc::SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"route catalog {}: parse failed",
			Catalog.display()
		));
	}

	Ok(super::super::Shape::Shapes::Fn(&Parsed.program))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
