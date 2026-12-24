//! # Worker::Kind::As_str: As_str

use super::Enum;


impl Enum {
	/// The lowercase identifier this kind serialises as.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::Classic => "classic",

			Enum::Module => "module",
		}
	}
}
