//! # Build::Runtime: compile the runtime sources into OUT_DIR

/// Compile the runtime sources into `OUT_DIR` as JavaScript.
///
/// The four are typed TypeScript beside `Source/Inline/Runtime.rs`, but what
/// the emitter needs is the JavaScript that runs - so the build compiles them
/// and the crate includes the result, not the source.
///
/// The output lands under the module's own address, `OUT_DIR/Inline/Runtime`,
/// so the `include_str!` paths in `Inline::Runtime` and the paths here are the
/// same string. Moving either half alone leaves the crate including a directory
/// nothing writes.
pub(super) fn Fn(
	Directives: &mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	let Source =
		PathBuf::from("Configuration/Source").join("Inline").join("Runtime");

	let Target = PathBuf::from(
		Hosted::Environment::Typed::ReadOutDirectory()
			.ok_or(std::env::VarError::NotPresent)?,
	)
	.join("Inline")
	.join("Runtime");

	std::fs::create_dir_all(&Target)?;

	for Each in ["decorate", "decorateParam", "decorateMetadata", "usingCtx"] {
		let Out = Target.join(format!("{}.js", Each));

		Compile::Fn(
			Directives,

			&Source.join(format!("{}.ts", Each)),

			&Out,

			Some("esm"),
		)?;
	}

	use std::path::PathBuf;

	Ok(())
}

use Compositional::Build::Build::BuildBuild as Build;

use super::Compile;
