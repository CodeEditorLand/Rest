//! # CLI::Run::Build::Watch::Pipeline::Run::Cargo: rebuild one Rust package with bounded jobs
//!
//! ## Contract
//!
//! - `Build(Land, Package) -> Result<(), String>`: runs `cargo build -p
//!   <Package>` in `Land` through `Hosted::Process::Run::Block` with inherited
//!   stdio and the bounded `CARGO_BUILD_JOBS` count from
//!   `Hosted::Execution::Worker::Cargo_Jobs`, records one `Rest.Cargo`
//!   `Hosted::Stage` row with wall, CPU and child peak working set for the
//!   Cargo workload, and returns an error naming the status on a non-zero exit.
//! - Telemetry is best-effort observation: it never changes the exit code or
//!   error.
//!
//! ## Limits
//!
//! - Child usage is the aggregate the shared `Hosted::Platform::Process::Usage`
//!   owner exposes through the process outcome; an unsupported field stays
//!   `None`.
//! - The running watcher keeps the old binary until it is restarted.

/// Rebuild `Package` with bounded Cargo jobs and record one `Rest.Cargo` stage.
pub(crate) fn Build(
	Land: &std::path::Path,

	Package: &str,
) -> Result<(), String> {
	let Jobs = Hosted::Execution::Worker::Cargo_Jobs().to_string();

	let (Outcome, Measured) = Hosted::Stage::Measure_Child(|| {
		let mut Specification = Specification::New(Program::Fn("cargo"))
			.With_Arguments(["build", "-p", Package])
			.With_WorkingDirectory(Land)
			.With_Stdout(Output::Inherit)
			.With_Stderr(Output::Inherit);

		Specification.Stdin = Stdin::Inherit;

		Specification
			.Environment
			.push((String::from("CARGO_BUILD_JOBS"), Jobs.clone()));

		match Process_Run::Block(&Specification, &Cancellation::New()) {
			Ok(Finished) => {
				let Usage = Finished.Usage;

				let Outcome = match Finished.Status {
					Status::Exited if Finished.Success => Ok(()),

					Status::Exited => {
						Err(format!(
							"cargo build -p {Package} failed (exit code {})",
							Finished
								.ExitCode
								.map(|Each| Each.to_string())
								.unwrap_or_else(|| String::from("signal"))
						))
					},

					Status::TimedOut => {
						Err(format!(
							"cargo build -p {Package} failed (timed out)"
						))
					},

					Status::Cancelled => {
						Err(format!(
							"cargo build -p {Package} failed (cancelled)"
						))
					},
				};

				(Outcome, Usage)
			},

			Err(Why) => {
				(
					Err(format!("cargo: {Why}")),
					Hosted::Platform::Process::Usage::Struct::Struct::default(),
				)
			},
		}
	});

	let Detail = match &Outcome {
		Ok(()) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(true)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Cargo",
		"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Run/Cargo.rs",
		Measured,
		Detail,
	));

	Outcome
}

use Hosted::Time::Scope::Scope as Cancellation;
use Hosted::Process::{
	Output::Output,
	Run as Process_Run,
	Specification::Specification,
	Status::Status,
	Stdin::Stdin,
};

use super::super::Owner::Program;
