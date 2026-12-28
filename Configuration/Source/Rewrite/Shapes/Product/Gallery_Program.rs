//! # Rewrite::Shapes::Product::Gallery_Program: render the boot gallery fallback from the authored product document
//!
//! ## Contract
//!
//! - `Render(Product:&serde_json::Value) -> Result<String, String>`: renders
//!   `const __LandGallery = <extensionsGallery>;` followed by a newline from
//!   the authored product document's `extensionsGallery` object. The gallery
//!   value is parsed as one OXC expression, placed in a typed `const`
//!   declaration built by `Syntactic::TypeScript::Emit::Const::Fn` and printed
//!   by OXC codegen (`Emit::Node::Fn`); no generated JavaScript is assembled by
//!   string interpolation. The Rest build script writes the text to
//!   `OUT_DIR/Rewrite/Program/Boot/GalleryProduct.js`; the boot `Backfill`
//!   fragment assigns that constant when the compiled product document omits
//!   the gallery, so neither the TypeScript fragment nor this crate holds a
//!   second gallery URL.
//! - Refuses a document whose `extensionsGallery` is not an object, or lacks a
//!   non-empty string `serviceUrl`, `itemUrl` or `resourceUrlTemplate`.
//!
//! ## Limits
//!
//! - Pure renderer: reads no files and writes nothing; the build script owns
//!   the path, watch and write.
//!
//! Because: `Element/Sky/Public/product.json` is the single authored product
//! source; the renderer fallback must carry the same gallery object Mountain's
//! `Common::Probe::Gallery` reads from that document.

/// Render the `const __LandGallery` JavaScript declaration for one product
/// document.
pub fn Render(Product:&serde_json::Value) -> Result<String, String> {

	let Gallery = Product
		.get("extensionsGallery")
		.filter(|Each| Each.is_object())
		.ok_or_else(|| {
			String::from(
				"product.json has no extensionsGallery object for the boot fallback",
			)
		})?;

	for Name in ["serviceUrl", "itemUrl", "resourceUrlTemplate"] {
		let Value =
			Gallery.get(Name).and_then(serde_json::Value::as_str).unwrap_or("");

		if Value.is_empty() {
			return Err(format!(
				"product.json extensionsGallery.{Name} is missing or empty"
			));
		}
	}

	let Allocator = Allocator::default();

	let Text = Gallery.to_string();

	let Value = Parse_Expression(&Allocator, &Text, SourceType::ts())
		.map_err(|Diagnostics| {
			let Messages = Diagnostics
				.iter()
				.map(|Each| Each.Message.clone())
				.collect::<Vec<_>>()
				.join("; ");

			format!(
				"product.json extensionsGallery does not parse as one expression: {Messages}"
			)
		})?;

	let Declaration = Const("__LandGallery", Value, &Allocator);

	let Statement = Statement::from(Declaration);

	Ok(Emit_Node(&Statement, Context::default().with_typescript()))
}

use Syntactic::TypeScript::{
	Emit::{Const::Fn as Const, Node::Fn as Emit_Node},
	Oxc::{Allocator, Ast::ast::Statement, Codegen::Context, SourceType},
	Parse::Expression::Fn as Parse_Expression,
};
