//! # Server::Product::Resolved

/// The selection families the store's `Freeze` rows and the product's declared
/// facts resolve to.
pub(crate) struct Struct {

	/// The substitution contracts.
	pub(crate) Contracts:Vec<Substitute::Type::Substitution::Struct>,

	/// The disabled subjects.
	pub(crate) Disabled:Vec<Disable::Selection::Struct>,

	/// The configuration selections: valid store `Configure` rows, or the
	/// declared `Configure::Witness::Fn()` when the store carries none.
	pub(crate) Configure:Vec<Configure::Selection::Struct>,

	/// The sequential entries.
	pub(crate) Sequential:Vec<Sequential::Selection::Struct>,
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
