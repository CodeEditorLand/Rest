//! # Identity::Space::Len: how many names the space holds

impl Space {

	/// How many names the space holds.
	pub fn Len(&self) -> usize { self.ByID.len() }
}

use super::IdentitySpace as Space;
