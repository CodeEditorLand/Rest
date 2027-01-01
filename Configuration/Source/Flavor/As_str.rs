//! # Flavor::As_str: the declared spelling of a flavour

impl RestFlavor {
	/// The spelling this flavour is declared with.
	pub fn As_str(&self) -> &'static str {
		match self {
			RestFlavor::Server => "Server",

			RestFlavor::Static => "Static",

			RestFlavor::ExtensionHost => "ExtensionHost",

			RestFlavor::ExtensionHostWorker => "ExtensionHostWorker",

			RestFlavor::WorkerBrowser => "WorkerBrowser",

			RestFlavor::Desktop => "Desktop",

			RestFlavor::IPC => "IPC",
		}
	}
}

use super::RestFlavor;
