//! # Flavor::As_str: the declared spelling of a flavour

impl Enum {

	/// The spelling this flavour is declared with.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::Server => "Server",

			Enum::Static => "Static",

			Enum::ExtensionHost => "ExtensionHost",

			Enum::ExtensionHostWorker => "ExtensionHostWorker",

			Enum::Desktop => "Desktop",

			Enum::IPC => "IPC",
		}
	}
}

use super::Enum;
