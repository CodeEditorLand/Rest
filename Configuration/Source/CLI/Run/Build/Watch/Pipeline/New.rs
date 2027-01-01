//! # CLI::Run::Build::Watch::Pipeline::New: build the runner for one workspace
//!
//! ## Contract
//!
//! - `Fn(Land, Dev, Port, Variant) -> Self`: builds the runner for `Land` and
//!   `Dev`, resolving the product policy once from `Server::Product::Fn::Fn`.
//!
//! ## Limits
//!
//! - The product policy is resolved once at construction; `Refresh_Drag`
//!   updates it later.

impl Runner {
	/// Build the runner for `Land` and `Dev`, resolving the product policy
	/// once.
	pub fn New(
		Land: PathBuf,

		Dev: PathBuf,

		Port: u16,

		Variant: Option<String>,
	) -> Self {
		let Out = Land.join("Element/Rest/Target/Microsoft/VSCode/out");

		Self {
			Land,

			Dev,

			Port,

			Product: std::sync::RwLock::new(crate::Server::Product::Fn::Fn(
				&Out,
				Flag!("Disable"),
				Flag!("DisableUIFixes"),
			)),

			Variant,
		}
	}
}

use std::path::PathBuf;

use super::Runner;
