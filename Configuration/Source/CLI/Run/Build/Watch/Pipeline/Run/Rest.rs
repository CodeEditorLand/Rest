//! # CLI::Run::Build::Watch::Pipeline::Run::Rest: rebuild the Rest compiler binary
//!
//! ## Contract
//!
//! - `Rest(&self) -> Result<(), String>`: runs `cargo build -p Rest` so the
//!   compiler binary is refreshed, with the bounded `CARGO_BUILD_JOBS` count
//!   from `Hosted::Execution::Worker::Cargo_Jobs`, through `Run::Cargo::Build`,
//!   which records one `Rest.Cargo` `Hosted::Stage` row with child usage.
//!
//! ## Limits
//!
//! - The running watcher keeps the old binary until it is restarted.

impl Runner {

	/// Rebuild the Rest compiler binary.
	pub(crate) async fn Rest(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Normal,

			move || super::Cargo::Build(&Land, "Rest"),
		)
		.await
		.await
		.map_err(|Each| format!("cargo task: {Each}"))?
	}
}

use super::super::Runner;
