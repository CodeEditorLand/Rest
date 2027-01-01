//! # Apply::Policy::New: the additive policy

impl<'a> Policy<'a> {

	/// No product policy: the additive set only, no contracts.
	pub fn Empty() -> Self {
		Self {
			Bundled: false,

			Configure: &[],

			Contracts: &[],

			Defines: &[],

			Disable: &[],

			Drag: None,

			Sequential: &[],

			Services: &[],

			Skip: false,

			SkipUI: false,
		}
	}
}

use super::ApplyPolicy as Policy;
