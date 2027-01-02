//! # Server::Product::Configured: apply the policy to every module under `Out`

impl ServerProduct {
	/// Apply the policy to every module under `Out`.
	pub fn Configured(&self, Out: &Path) -> Apply::Report::ApplyReportRow {
		Apply::Configured::Fn(Out, &self.Policy())
	}
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Substitute,
};
use super::ServerProduct;
