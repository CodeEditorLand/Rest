//! # Apply::Policy: the product policy one apply run holds constant across every module

/// The product policy one apply run holds constant across every module.
///
/// The named fields keep the axes from being reordered at a call site and make
/// a new axis one field rather than one more positional parameter.
pub struct ApplyPolicy<'a> {

	/// The substitution contracts this product selected.
	pub Contracts: &'a [Type::Substitution::TypeSubstitution],

	/// Whether the product is bundled; a bundled product keeps its static
	/// graph.
	pub Bundled: bool,

	/// The disabled subjects this product selected, with their current module
	/// locators.
	pub Disable: &'a [crate::Disable::Selection::DisableSelectionRow],

	/// The configuration properties this product selected to flip.
	pub Configure: &'a [crate::Configure::Selection::ConfigureSelection],

	/// The fold rules this product selected: `(source, export) -> literal`.
	pub Defines: &'a [crate::Define::Rule::DefineRuleRow],

	/// The entry modules this product selected to load sequentially.
	pub Sequential:
		&'a [crate::Sequential::Selection::SequentialSelectionRow],

	/// The service tokens this product replaces. Empty means every supplied
	/// contract; non-empty is the product's decision.
	pub Services: &'a [&'a str],

	/// The master `Disable` gate: true skips every payload and transform.
	pub Skip: bool,

	/// The `DisableUIFixes` gate: true skips the UI/rendering payloads.
	pub SkipUI: bool,

	/// The drag/no-drag selectors extracted from the tree's CSS; `None`
	/// renders the `Drag` payload with empty lists.
	pub Drag:
		Option<&'a crate::Rewrite::Shapes::Drag::Selectors::DragSelectors>,
}

pub mod New;

use crate::Substitute::Type;
