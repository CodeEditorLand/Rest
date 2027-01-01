//! # Disable::Subject: what a selection is about

/// What a selection is about, in the architecture rather than in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisableSubjectEnum {

	/// A capability the product does not provide.
	Capability(String),

	/// A contribution, named by the identity VS Code itself declares.
	Contribution(String),
}
