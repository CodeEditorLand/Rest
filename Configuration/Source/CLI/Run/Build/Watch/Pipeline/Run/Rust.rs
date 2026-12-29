//! # CLI::Run::Build::Watch::Pipeline::Run::Rust: rebuild Mountain's Rust binary
//!
//! ## Contract
//!
//! - `Rust(&self) -> Result<(), String>`: runs `cargo build -p Mountain` so the
//!   debug binary is refreshed, with the bounded `CARGO_BUILD_JOBS` count from
//!   `Hosted::Execution::Worker::Cargo_Jobs`.
//!
//! ## Limits
//!
//! - A failed build returns an error naming the status.

impl Runner {
	/// Rebuild Mountain's Rust binary.
	pub(crate) async fn Rust(&self) -> Result<(), String> {
		let Land = self.Land.clone();

		tokio::task::spawn_blocking(move || {
			let Jobs = Hosted::Execution::Worker::Cargo_Jobs().to_string();

			let Status = R!((Command::new(Program::Fn("cargo"))
				.current_dir(&Land)
				.env("CARGO_BUILD_JOBS", Jobs)
				.args(["build", "-p", "Mountain"])
				.status()) |> Context("cargo"))?;

			match Status.success() {
				true => Ok(()),

				false => {
					Err(format!("cargo build -p Mountain failed ({Status})"))
				},
			}
		})
		.await
		.map_err(|Each| format!("cargo task: {Each}"))?
	}
}

use std::process::Command;

use super::super::{Owner::Program, Runner};
