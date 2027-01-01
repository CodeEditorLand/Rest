//! # StaticBlock::Refs: collects the spans of class-name references inside one static block

/// Collects the spans of class-name references inside one static block.
pub(super) struct StaticBlockRefs<'a> {
	/// The class name a reference must spell.
	pub(super) Name: &'a str,

	/// The class's resolved symbol, when the class has one.
	pub(super) Symbol: Option<Syntactic::TypeScript::Oxc::Semantic::SymbolId>,

	/// The semantic scoping that resolves each reference id.
	pub(super) Scoping: &'a Syntactic::TypeScript::Oxc::Semantic::Scoping,

	/// The byte spans of the references found so far.
	pub(super) Found: Vec<(usize, usize)>,
}

pub mod ImplVisit;
