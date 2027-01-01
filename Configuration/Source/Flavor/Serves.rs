//! # Flavor::Serves: whether a flavour serves the tree itself

impl RestFlavor {
	/// Whether this flavour serves the tree itself.
	pub fn Serves(&self) -> bool {
		match self {
			RestFlavor::Server => true,

			RestFlavor::Static => false,

			RestFlavor::ExtensionHost => false,

			RestFlavor::ExtensionHostWorker => false,

			RestFlavor::WorkerBrowser => false,

			RestFlavor::Desktop => false,

			RestFlavor::IPC => false,
		}
	}
}

use super::RestFlavor;
