//! # CLI::Run::Build::Watch::Pipeline::Run::Rest: rebuild the Rest compiler binary
//!
//! ## Contract
//!
//! - `Rest(&self) -> Result<(), String>`: runs `cargo build -p Rest` so the
//!   compiler binary is refreshed, with the bounded `CARGO_BUILD_JOBS` count
//!   from `Hosted::Execution::Worker::Cargo_Jobs`.
//!
//! ## Limits
//!
//! - The running watcher keeps the old binary until it is restarted.

impl Runner {
	/// Rebuild the Rest compiler binary.
	pub(crate) async fn Rest(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		tokio::task::spawn_blocking(move || {
			let Jobs = Hosted::Execution::Worker::Cargo_Jobs().to_string();

			let Status = R!((Command::new(Program::Fn("cargo"))
				.current_dir(&Land)
				.env("CARGO_BUILD_JOBS", Jobs)
				.args(["build", "-p", "Rest"])
				.status()) |> Context("cargo"))?;

			match Status.success() {
				true => Ok(()),

				false => Err(format!("cargo build -p Rest failed ({Status})")),
			}
		})
		.await
		.map_err(|Each| format!("cargo task: {Each}"))?
	}
}

use std::process::Command;

use super::super::{Owner::Program, Runner};
