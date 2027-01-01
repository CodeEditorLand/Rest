//! # Identity::Space::Name: the name behind a handle

impl Space {

	/// The name behind a handle, or `None` when the handle is not from here.
	pub fn Name(&self, Handle:u32) -> Option<&str> {
		self.ByID.get(Handle as usize).map(|Each| Each.as_str())
	}
}

use super::IdentitySpace as Space;
