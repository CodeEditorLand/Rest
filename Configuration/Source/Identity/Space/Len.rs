//! # Identity::Space::Len: how many names the space holds

use super::Struct as Space;

impl Space {
	/// How many names the space holds.
	pub fn Len(&self) -> usize { self.ByID.len() }
}
