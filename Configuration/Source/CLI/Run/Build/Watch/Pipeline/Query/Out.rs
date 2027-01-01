//! # CLI::Run::Build::Watch::Pipeline::Query::Out: the compiled output root
//!
//! ## Contract
//!
//! - `Out(&self) -> PathBuf`: the Rest tree's compiled output root
//!   (`Element/Rest/Target/Microsoft/VSCode/out`).
//!
//! ## Limits
//!
//! - It joins the Land root; it does not check that the path exists.

impl Runner {

	/// The Rest tree's compiled output root.
	pub(crate) fn Out(&self) -> PathBuf {
		self.Land.join("Element/Rest/Target/Microsoft/VSCode/out")
	}
}

use std::path::PathBuf;

use super::super::Runner;
