//! # Substitute::Type::Materialization::TypeMaterialization: the result of materialising one substitution

/// The result of materialising one substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeMaterialization {
	/// The module was produced.
	Ok {
		/// The relative specifier the module imports from.
		Specifier: String,

		/// The deterministic ESM text.
		Source: String,
	},

	/// The module was refused.
	Refused {
		/// Why, in the contract's own vocabulary.
		Reason: String,
	},
}
