//! # Server::Product::Resolved: the selection families the store's `Freeze` rows and the product's declared facts resolve to

/// The selection families the store's `Freeze` rows and the product's declared
/// facts resolve to.
pub(crate) struct ProductResolvedRow {
	/// The substitution contracts.
	pub(crate) Contracts: Vec<Substitute::Type::Substitution::TypeSubstitution>,

	/// The disabled subjects.
	pub(crate) Disabled: Vec<Disable::Selection::DisableSelectionRow>,

	/// The configuration selections: valid store `Configure` rows, or the
	/// declared `Configure::Witness::Fn()` when the store carries none.
	pub(crate) Configure: Vec<Configure::Selection::ConfigureSelection>,

	/// The sequential entries.
	pub(crate) Sequential: Vec<Sequential::Selection::SequentialSelectionRow>,
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Substitute,
};
