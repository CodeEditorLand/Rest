//! # Define::Folding::Const::Truthy: JavaScript truthiness of the value

impl Const {

	/// JavaScript truthiness of the value.
	pub(in crate::Define) fn Truthy(&self) -> bool {
		match self {
			Self::Bool(Each) => *Each,

			Self::Number(Each) => *Each != 0.0 && !Each.is_nan(),

			Self::Text(Each) => !Each.is_empty(),

			Self::Null | Self::Undefined => false,
		}
	}
}

use super::FoldingConst as Const;
