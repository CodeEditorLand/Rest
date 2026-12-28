//! # Flavor::Parse: read a flavour from its declared spelling

impl Enum {

	/// Read a flavour from its declared spelling.
	///
	/// An unknown spelling prints a refusal and exits the process with status
	/// 1.
	pub fn Parse(Value:&str) -> Self {
		match Value {
			"Static" | "Web" => Enum::Static,

			"ExtensionHost" | "Extension" => Enum::ExtensionHost,

			"ExtensionHostWorker" | "Worker" => Enum::ExtensionHostWorker,

			"Desktop" | "Electron" => Enum::Desktop,

			"IPC" => Enum::IPC,

			"Server" | "" => Enum::Server,

			Other => {
				eprintln!(
					"refused	Product={} (expected Server, Static, \
					 ExtensionHost, ExtensionHostWorker, Desktop or IPC)",
					Other
				);

				std::process::exit(1);
			},
		}
	}
}

use super::Enum;
