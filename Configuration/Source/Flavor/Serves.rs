//! # Flavor::Serves: whether a flavour serves the tree itself

use super::Enum;

impl Enum {
	/// Whether this flavour serves the tree itself.
	pub fn Serves(&self) -> bool {
		match self {
			Enum::Server => true,

			Enum::Static => false,

			Enum::ExtensionHost => false,

			Enum::ExtensionHostWorker => false,

			Enum::Desktop => false,

			Enum::IPC => false,
		}
	}
}
