//! # Realize::Context: what the caller knows that the text does not carry

/// What the caller knows that the text does not carry.
pub struct RealizeContextRow<'a> {
	/// The substitution contracts this product selected.
	pub Contracts:
		&'a [crate::Substitute::Type::Substitution::TypeSubstitution],

	/// Whether the sibling `.map` exists for this module.
	pub MapExists: bool,

	/// Whether the product is bundled; a bundled product keeps its static
	/// graph.
	pub Bundled: bool,

	/// The disabled subjects this product selected, with their current module
	/// locators. Supplied by the caller: the compiler holds no product policy.
	pub Disable: &'a [crate::Disable::Selection::DisableSelectionRow],

	/// The configuration properties this product selected to flip.
	pub Configure: &'a [crate::Configure::Selection::ConfigureSelection],

	/// The fold rules this product selected: `(source, export) -> literal`.
	pub Defines: &'a [crate::Define::Rule::DefineRuleRow],

	/// The entry modules this product selected to load sequentially.
	pub Sequential:
		&'a [crate::Sequential::Selection::SequentialSelectionRow],

	/// The service tokens this product replaces. Empty means every supplied
	/// contract; non-empty is the product's decision, and the module locator
	/// is then only how Rest finds the service.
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
