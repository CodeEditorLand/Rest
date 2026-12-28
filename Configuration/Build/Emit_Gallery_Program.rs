//! # Build::Emit_Gallery_Program: emit the workbench gallery fallback from the authored product document

/// Emit `OUT_DIR/Rewrite/Program/Boot/GalleryProduct.js` — the
/// `const __LandGallery` declaration the boot `Backfill` fragment installs
/// when the compiled product document omits `extensionsGallery` — from the
/// single authored `Element/Sky/Public/product.json`, and watch that document
/// so an edit re-runs this build script.
///
/// # Errors
///
/// Returns an error when the product document cannot be read or parsed, when
/// its `extensionsGallery` is missing or incomplete
/// (`Rewrite::Shapes::Product::Gallery_Program::Render`), or when the
/// generated program cannot be written.
pub(super) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	let At = std::path::Path::new("../Sky/Public/product.json");

	Directives.Watch(&At.display().to_string());

	let Text = std::fs::read_to_string(At)?;

	let Product:serde_json::Value = serde_json::from_str(&Text)?;

	let Program = crate::Gallery_Program::Render(&Product)?;

	let Out = std::path::PathBuf::from(
		Hosted::Environment::Typed::ReadOutDirectory()
			.ok_or(std::env::VarError::NotPresent)?,
	)
		.join("Rewrite/Program/Boot/GalleryProduct.js");

	if let Some(Parent) = Out.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	std::fs::write(Out, Program)?;

	Ok(())
}

use std::path::Path;

use Compositional::Build::Build::Struct as Build;
