//! # Configuration::ModuleFormat::As_str: the format's lowercase spelling
//!
//! ## Contract
//!
//! - `As_str(&self) -> &'static str`: the lowercase spelling the format
//!   serialises as.
//!
//! ## Limits
//!
//! - It is a total match over the variants.

impl ConfigurationModuleFormat {

	/// The lowercase spelling this format serialises as.
	pub fn As_str(&self) -> &'static str {
		match self {
			ConfigurationModuleFormat::CommonJS => "commonjs",

			ConfigurationModuleFormat::EsModule => "esmodule",

			ConfigurationModuleFormat::Amd => "amd",

			ConfigurationModuleFormat::Umd => "umd",

			ConfigurationModuleFormat::None => "none",
		}
	}
}

use super::ConfigurationModuleFormat;
