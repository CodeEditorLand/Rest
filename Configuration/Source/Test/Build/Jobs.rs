//! # Test::Build::Jobs: the bounded worker count for the test compile
//!
//! ## Contract
//!
//! - `Max`: the hard ceiling of the default worker count (16), matching the
//!   product compiler's parallel cap.
//! - `Fn() -> usize`: reads `LandTestJobs` and returns the bounded worker
//!   count; unset, blank or unparsable values fall back to the default.
//! - `Fn_From(Option<&str>) -> usize`: the pure form for tests. The default is
//!   `available_parallelism().min(Max)`, at least one. A positive explicit
//!   value is clamped to `1..=available_parallelism()` so a typo can never
//!   spawn more workers than the machine has cores; zero/negative/garbage
//!   values fall back to the default.
//! - `MUST` be deterministic for a given machine and environment value: the
//!   count decides only scheduling, never output bytes.
//!
//! ## Limits
//!
//! - The pool is created per compile pass by `Test::Build::Compile::Fn`; this
//!   leaf holds no global pool or counter.
//! - The count is not part of the content-addressed artifact digest: the same
//!   sources and config emit identical bytes under any worker count.

/// The default worker ceiling.
pub const Max:usize = 16;

/// Read `LandTestJobs` and return the bounded worker count.
pub fn Fn() -> usize { Fn_From(std::env::var("LandTestJobs").ok().as_deref()) }

/// Pure bounded worker count from an optional raw value.
pub fn Fn_From(Raw:Option<&str>) -> usize {

	let Available = std::thread::available_parallelism()
		.map(|Each| Each.get())
		.unwrap_or(4)
		.max(1);

	let Default = Available.min(Max);

	let Requested = Raw
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.and_then(|Each| Each.parse::<usize>().ok())
		.filter(|Each| *Each > 0);

	match Requested {
		Some(Value) => Value.min(Available).max(1),

		None => Default,
	}
}
