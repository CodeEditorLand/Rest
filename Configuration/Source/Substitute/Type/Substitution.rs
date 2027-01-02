//! # Substitute::Type::Substitution::TypeSubstitution: one selected module substitution

/// One selected module substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSubstitution {
	/// The substitution's identity, for a receipt.
	pub Identity: String,

	/// The upstream module being replaced, as a path inside the module root.
	pub OriginalModule: String,

	/// The provider module, as a path inside the module root.
	pub ProviderModule: String,

	/// The exports the original module must keep.
	pub Exports: Vec<ExportBinding>,

	/// Whether `default` is forwarded as well.
	pub IncludeDefault: bool,

	/// The upstream service token this contract is about.
	///
	/// A module path is where the service is realised today; the token is what
	/// the service *is*. Selection by token survives a module move.
	pub Service: &'static str,

	/// What the module's contract actually is.
	pub Surface: Surface,
}

use crate::Substitute::Type::{
	ExportBinding::TypeExportBinding as ExportBinding,
	Surface::TypeSurfaceEnum as Surface,
};
