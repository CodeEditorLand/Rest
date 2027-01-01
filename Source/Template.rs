//! # Template: the Element index card for Rest
//!
//! ## Contract
//!
//! - `Emoji`: `⛱️`, the emoji the index card leads with.
//! - `Template(<Model>) -> impl View + use<'_>`: renders the card `"<Emoji>
//!   [**<Name>**](<URL>)"` from the model
//!   `TemplateCore::Model::TemplateCoreModelRow`.
//! - `MUST` take the name and link from `<Model>`, not from literals
//!   (mechanism: interpolated `Model.Name` and `Model.URL`).
//!
//! ## Limits
//!
//! - Does not write or edit `Land/Element/README.md`; `Maintain Template`
//!   collects this file, feeds the model and writes the index.
//! - The literal pieces are HTML-inert; interpolated values are escaped by
//!   Topcoat.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "⛱️";

/// Render this Element's index card.
pub fn Template(Model: &Model) -> impl View + use<'_> {
	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};
use ::TemplateCore::Model::TemplateCoreModelRow as Model;
