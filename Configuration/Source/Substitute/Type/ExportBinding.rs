//! # Substitute::Type::ExportBinding::TypeExportBinding: one exported name, before and after the substitution

/// One exported name, before and after the substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeExportBinding {
	/// The name the upstream module exports.
	pub Original: String,

	/// The name the provider module exports.
	pub Replacement: String,
}
