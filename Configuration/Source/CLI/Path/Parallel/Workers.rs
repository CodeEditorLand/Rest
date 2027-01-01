//! # CLI::Path::Parallel::Workers: how many builds may run at once
//!
//! ## Contract
//!
//! - `Fn() -> usize`: resolves the Compiler workload through
//!   `Hosted::Execution::Worker` with the typed `REST_WORKERS` override
//!   (`Hosted::Environment::Typed::ReadRestWorkers`); the adaptive default is
//!   bounded by CPU parallelism and available memory and a positive explicit
//!   override is clamped to CPU parallelism.
//!
//! ## Limits
//!
//! - Zero, negative or unparseable `REST_WORKERS` falls back to the adaptive
//!   default; no local cap, machine probe or raw environment read exists here.

/// How many builds may run at once.
pub(super) fn Fn() -> usize {

	Hosted::Execution::Worker::Resolve_Environment(
		Hosted::Execution::Worker::Workload::Compiler,

		Hosted::Environment::Typed::ReadRestWorkers(),
	)
}
