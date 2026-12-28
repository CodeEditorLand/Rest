//! # Define::Folding::Folder: the visitor that replaces constant-tested branches

/// The visitor that replaces a constant-tested branch or constant expression
/// by its value.
pub(super) struct Struct<'s> {

	pub(super) Text:&'s str,

	pub(super) Edits:Vec<Patch::Edit::Struct>,
}

pub mod ImplVisit;

use Syntactic::Text::Patch as Patch;
