//! # Worker::Kind::As_str: As_str

impl WorkerKindEnum {

	/// The lowercase identifier this kind serialises as.
	pub fn As_str(&self) -> &'static str {
		match self {
			WorkerKindEnum::Classic => "classic",

			WorkerKindEnum::Module => "module",
		}
	}
}

use super::WorkerKindEnum;
