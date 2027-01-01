//! # CLI::Run::Build::Watch::Pipeline::Run::Rust: rebuild Mountain's Rust binary
//!
//! ## Contract
//!
//! - `Rust(&self) -> Result<(), String>`: runs `cargo build -p Mountain` so the
//!   debug binary is refreshed, with the bounded `CARGO_BUILD_JOBS` count from
//!   `Hosted::Execution::Worker::Cargo_Jobs`, through `Run::Cargo::Build`,
//!   which records one `Rest.Cargo` `Hosted::Stage` row with child usage.
//!
//! ## Limits
//!
//! - A failed build returns an error naming the status.

impl Runner {

	/// Rebuild Mountain's Rust binary.
	pub(crate) async fn Rust(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Normal,

			move || super::Cargo::Build(&Land, "Mountain"),
		)
		.await
		.await
		.map_err(|Each| format!("cargo task: {Each}"))?
	}
}

use super::super::Runner;
