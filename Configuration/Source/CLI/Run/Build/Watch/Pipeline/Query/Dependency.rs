//! # CLI::Run::Build::Watch::Pipeline::Query::Dependency: the pinned Editor root
//!
//! ## Contract
//!
//! - `Dependency(&self) -> PathBuf`: the pinned Editor root the compile profile
//!   reads its tsconfig from (`Dependency/Microsoft/Dependency/Editor`).
//!
//! ## Limits
//!
//! - It joins the Land root; it does not check that the path exists.

impl Runner {

	/// The pinned Editor root the compile profile reads its tsconfig from.
	pub(crate) fn Dependency(&self) -> PathBuf {
		self.Land.join("Dependency/Microsoft/Dependency/Editor")
	}
}

use std::path::PathBuf;

use super::super::Runner;
