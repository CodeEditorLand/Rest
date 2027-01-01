//! # Flavor::Parse: read a flavour from its declared spelling

impl RestFlavor {
	/// Read a flavour from its declared spelling.
	///
	/// An unknown spelling prints a refusal and exits the process with status
	/// 1.
	pub fn Parse(Value:&str) -> Self {
		match Value {
			"Static" | "Web" => RestFlavor::Static,

			"ExtensionHost" | "Extension" => RestFlavor::ExtensionHost,

			"ExtensionHostWorker" | "Worker" => RestFlavor::ExtensionHostWorker,

			"WorkerBrowser" => RestFlavor::WorkerBrowser,

			"Desktop" | "Electron" => RestFlavor::Desktop,

			"IPC" => RestFlavor::IPC,

			"Server" | "" => RestFlavor::Server,

			Other => {
				eprintln!(
					"refused	Product={} (expected Server, Static, \
					 ExtensionHost, ExtensionHostWorker, WorkerBrowser, \
					 Desktop or IPC)",
					Other
				);

				std::process::exit(1);
			},
		}
	}
}

use super::RestFlavor;
