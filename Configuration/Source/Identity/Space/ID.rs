//! # Identity::Space::ID: the handle for a name, minting one on first sight

impl Space {
	/// The handle for a name, minting one on first sight.
	pub fn ID(&mut self, Name: &str) -> u32 {
		match self.ByName.get(Name) {
			Some(Each) => *Each,

			None => {
				let Handle = self.ByID.len() as u32;

				self.ByName.insert(Name.to_string(), Handle);

				self.ByID.push(Name.to_string());

				Handle
			},
		}
	}
}

use super::IdentitySpace as Space;
