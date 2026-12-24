//! # Server::Product::Resolved

use std::path::Path;

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;


/// The selection families the store's `Freeze` rows and the product's declared
/// facts resolve to.
pub(crate) struct Struct {
	/// The substitution contracts.
	pub(crate) Contracts:Vec<Substitute::Type::Substitution::Struct>,

	/// The disabled subjects.
	pub(crate) Disabled:Vec<Disable::Selection::Struct>,

	/// The configuration selections.
	pub(crate) Configure:Vec<Configure::Selection::Struct>,

	/// The sequential entries.
	pub(crate) Sequential:Vec<Sequential::Selection::Struct>,
}
