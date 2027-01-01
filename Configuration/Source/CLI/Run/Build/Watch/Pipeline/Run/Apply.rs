//! # CLI::Run::Build::Watch::Pipeline::Run::Apply: run the action for one changed owner
//!
//! ## Contract
//!
//! - `Apply(&self, <Kind>) -> Result<(), String>`: runs the action for one
//!   changed owner (`VSCode`, `Rewrite`, `Rest`, `Package` or `Rust`).
//!
//! ## Limits
//!
//! - It dispatches only; each action owns its behaviour.

impl Runner {

	/// Run the action for one changed owner.
	pub async fn Apply(&self, Kind:&Kind) -> Result<(), String> {
		match Kind {
			Kind::VSCode(File) => self.VSCode(File),

			Kind::Rewrite(File) => self.Rewrite(File),

			Kind::Rest(_) => self.Rest().await,

			Kind::Package(Name) => self.Package(Name).await,

			Kind::Rust => self.Rust().await,
		}
	}
}

use super::super::{Kind::PipelineKindEnum as Kind, Runner};
