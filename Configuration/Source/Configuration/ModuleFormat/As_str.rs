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

impl Enum {

	/// The lowercase spelling this format serialises as.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::CommonJS => "commonjs",

			Enum::EsModule => "esmodule",

			Enum::Amd => "amd",

			Enum::Umd => "umd",

			Enum::None => "none",
		}
	}
}

use super::Enum;
