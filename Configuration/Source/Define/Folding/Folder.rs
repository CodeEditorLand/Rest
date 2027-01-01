//! # Define::Folding::Folder: the visitor that replaces constant-tested branches

/// The visitor that replaces a constant-tested branch or constant expression
/// by its value.
pub(super) struct FoldingFolder<'s> {
	pub(super) Text: &'s str,

	pub(super) Edits: Vec<Patch::Edit::PatchEdit>,
}

pub mod ImplVisit;

use Syntactic::Text::Patch;
