//! # Build::Scripts: compile every source script into OUT_DIR

/// Compile every source script into `OUT_DIR/<relative>.js`.
///
/// A source script is a TypeScript file beside its owning module
/// (`Source/Rewrite/Program.rs` under `Rewrite/Program/`,
/// `Source/Rewrite/Builtin.rs` under `Rewrite/Builtin/`,
/// `Source/Rewrite/Search.rs` under `Rewrite/Search/`,
/// `Source/Strip.rs` under `Strip/`, ...): real code, compiled by OXC to
/// the JavaScript the crate includes. `Inline/` is compiled by `Runtime` with
/// an explicit format, and `Rewrite/Polyfill/` is bundled by
/// `Server::Polyfill` at tree-build time with Rolldown.
pub(super) fn Fn(
	Directives: &mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	let Source = PathBuf::from("Configuration/Source");

	Walk::Fn(
		Directives,

		&Source,

		&Source,

		&PathBuf::from(
			Hosted::Environment::Typed::ReadOutDirectory()
				.ok_or(std::env::VarError::NotPresent)?,
		),
	)?;

	// One summary line after the last compile stage, only when the reactor
	// build gate is on.
	super::Compile::Cache::Report();

	use std::path::PathBuf;

	Ok(())
}

use Compositional::Build::Build::BuildBuild as Build;

use super::Walk;
