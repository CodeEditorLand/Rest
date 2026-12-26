//! # CLI::Run::Build::Watch::Pipeline::Run::Rest: rebuild the Rest compiler binary
//!
//! ## Contract
//!
//! - `Rest(&self) -> Result<(), String>`: runs `cargo build -p Rest` so the
//!   compiler binary is refreshed.
//!
//! ## Limits
//!
//! - The running watcher keeps the old binary until it is restarted.

impl Runner {

	/// Rebuild the Rest compiler binary.
	pub(crate) async fn Rest(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		tokio::task::spawn_blocking(move || {
			let Status = Command::new("cargo")
				.current_dir(&Land)
				.args(["build", "-p", "Rest"])
				.status()
				.map_err(|Each| format!("cargo: {Each}"))?;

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

use super::super::Runner;
