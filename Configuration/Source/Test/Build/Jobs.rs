//! # Test::Build::Jobs: the memory-aware bounded worker count for test compiles
//!
//! ## Contract
//!
//! - `Fn() -> usize`: reads `LandTestJobs` through the typed environment
//!   registry and resolves the Compiler workload with
//!   `Hosted::Execution::Worker`.
//! - `Fn_From(Option<&str>) -> usize`: the raw-override form for tests,
//!   resolving through `Hosted::Execution::Worker::Resolve_Raw` with live host
//!   resources.
//! - The adaptive default is bounded by CPU parallelism and available memory
//!   with the Compiler per-worker estimate; a positive explicit override is
//!   clamped to CPU parallelism; zero, negative, blank or unparsable text uses
//!   the adaptive default.
//! - `MUST` be deterministic for a given machine and environment value: the
//!   count decides only scheduling, never output bytes.
//!
//! ## Limits
//!
//! - The pool is created per compile pass by `Test::Build::Compile::Fn`; this
//!   leaf holds no global pool or counter.
//! - The count is not part of the content-addressed artifact digest: the same
//!   sources and config emit identical bytes under any worker count.

/// Read `LandTestJobs` and return the bounded worker count.
pub fn Fn() -> usize {

	Hosted::Execution::Worker::Resolve_Environment(
		Hosted::Execution::Worker::Workload::Compiler,

		Hosted::Environment::Typed::ReadLandTestJobs(),
	)
}

/// Pure bounded worker count from an optional raw value.
pub fn Fn_From(Raw:Option<&str>) -> usize {

	Hosted::Execution::Worker::Resolve_Raw(
		Hosted::Execution::Worker::Workload::Compiler,

		Hosted::Execution::Worker::Resources::Read(),

		Raw,
	)
}
