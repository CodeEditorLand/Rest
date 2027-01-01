//! # Define::Folding::Const::Equal: equality of two constants of the same kind

impl Const {
	/// Equality of two constants of the same kind.
	pub(in crate::Define) fn Equal(&self, Other: &Self) -> bool {
		match (self, Other) {
			(Self::Bool(A), Self::Bool(B)) => A == B,

			(Self::Number(A), Self::Number(B)) => A == B,

			(Self::Text(A), Self::Text(B)) => A == B,

			(Self::Null, Self::Null) => true,

			(Self::Undefined, Self::Undefined) => true,

			_ => false,
		}
	}
}

use super::FoldingConst as Const;
