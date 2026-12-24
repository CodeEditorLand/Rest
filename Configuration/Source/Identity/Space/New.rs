//! # Identity::Space::New: an empty space

use super::Struct as Space;

impl Space {
	/// An empty space.
	pub fn New() -> Space { Space::default() }
}
