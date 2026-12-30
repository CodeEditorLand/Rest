//! # CLI::Run::Build::Watch::Pipeline::Run::Cargo: rebuild one Rust package with bounded jobs
//!
//! ## Contract
//!
//! - `Build(Land, Package) -> Result<(), String>`: runs `cargo build -p <Package>`
//!   in `Land` with the bounded `CARGO_BUILD_JOBS` count from
//!   `Hosted::Execution::Worker::Cargo_Jobs`, records one `Rest.Cargo`
//!   `Hosted::Stage` row with wall, CPU and child peak working set for the
//!   Cargo workload, and returns an error naming the status on a non-zero exit.
//! - Telemetry is best-effort observation: it never changes the exit code or
//!   error.
//!
//! ## Limits
//!
//! - Child usage is the aggregate the shared
//!   `Hosted::Platform::Process::Usage` owner exposes for the platform; an
//!   unsupported field stays `None`.
//! - The running watcher keeps the old binary until it is restarted.

/// Rebuild `Package` with bounded Cargo jobs and record one `Rest.Cargo` stage.
pub(crate) fn Build(Land:&std::path::Path, Package:&str) -> Result<(), String> {
	let Jobs = Hosted::Execution::Worker::Cargo_Jobs().to_string();

	let ((Outcome, _Child_Usage), Measured) =
		Hosted::Stage::Measure_Child(|| {
			let Spawned = std::process::Command::new(Program::Fn("cargo"))
				.current_dir(Land)
				.env("CARGO_BUILD_JOBS", &Jobs)
				.args(["build", "-p", Package])
				.spawn();

			match Spawned {
				Ok(mut Child) => {
					match Hosted::Platform::Process::Usage::Wait_Child(
						&mut Child,
					) {
						Ok((Status, Usage)) => {
							let Outcome = match Status.success() {
								true => Ok(()),

								false => Err(format!(
									"cargo build -p {Package} failed 									 ({Status})"
								)),
							};

							(Outcome, Usage)
						},

						Err(Cause) => (
							Err(format!("cargo: {Cause}")),

							Hosted::Platform::Process::Usage::Usage::default(
							),
						),
					}
				},

				Err(Cause) => (
					Err(format!("cargo: {Cause}")),

					Hosted::Platform::Process::Usage::Usage::default(),
				),
			}
		});

	let Detail = match &Outcome {
		Ok(()) => Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Uncached,

			Hosted::Stage::Why_Rebuilt::Always_Run,
		)
		.With_Changed(true),

		Err(_) => Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Uncached,

			Hosted::Stage::Why_Rebuilt::Always_Run,
		)
		.With_Success(false),
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Cargo",

		"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Run/Cargo.rs",

		Measured,

		Detail,
	));

	Outcome
}

use super::super::Owner::Program;
