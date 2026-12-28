//! # CLI::Run::Build::Watch::Pipeline::Query::Src: the pinned Editor source root
//!
//! ## Contract
//!
//! - `Src(&self) -> PathBuf`: the pinned Editor source root
//!   (`Dependency/Microsoft/Dependency/Editor/src`).
//!
//! ## Limits
//!
//! - It joins the Land root; it does not check that the path exists.

impl Runner {

	/// The pinned Editor source root.
	pub(crate) fn Src(&self) -> PathBuf {
		self.Land.join("Dependency/Microsoft/Dependency/Editor/src")
	}
}

use std::path::PathBuf;

use super::super::Runner;
