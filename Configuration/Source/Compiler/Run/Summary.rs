//! # Compiler::Run::Summary: the totals a build prints, and its telemetry
//!
//! ## Contract
//!
//! - `Struct`: the counts, phase durations, start time, parallel flag and
//!   `Console`-only telemetry fields one build reports.
//! - `Fn(Each: &Struct)`: prints total processed, successful, failed, elapsed,
//!   walk, compile, per-file sum, lock wait and wall times; under `Console` it
//!   also emits the `rest.compile` span and log entry.
//! - `MUST` keep the per-file sum raw: under `Parallel` it can exceed the wall
//!   clock (mechanism: printed directly from `Totals.Elapsed`).
//! - Refuses a success log for a failed run: the log level is `info` only when
//!   `Failed == 0`, otherwise `error` (mechanism: `match FailedCount`).
//!
//! ## Limits
//!
//! - The telemetry span and log entry exist only under the `Console` feature.

use crate::Compiler::Metric;

/// The numbers one build reports.
pub struct Struct {

	/// Files compiled without a diagnostic.
	pub Count:usize,

	/// Files that failed.
	pub Failed:usize,

	/// The compiler's own totals.
	pub Totals:Metric::Struct,

	/// Time spent walking the roots.
	pub Walked:std::time::Duration,

	/// Time spent compiling.
	pub Compiled:std::time::Duration,

	/// When the run started.
	pub Started:std::time::Instant,

	/// Whether the run used the concurrent driver.
	pub Parallel:bool,

	/// Files the walk found.
	#[cfg(feature = "Console")]
	pub FileCount:usize,

	/// Telemetry timestamp taken when the run started.
	#[cfg(feature = "Console")]
	pub Telemetry_Start:u64,
}

/// Print the compilation summary and, under `Console`, record the telemetry
/// span and log entry.
pub fn Fn(Each:&Struct) {

	println!("\n=== Compilation Summary ===");

	println!("Total files processed: {}", Each.Totals.Count);

	println!("Successful: {}", Each.Count);

	println!("Failed: {}", Each.Failed);

	println!("Time elapsed: {:?}\n", Each.Totals.Elapsed);

	// Reported raw, not as a decomposition: under `Parallel` the per-file
	// sum counts every worker's span at once, so it can exceed the wall
	// clock. What the four numbers separate is which phase moved - a walk
	// that grew is a tree or a filesystem, a compile that grew is parsing,
	// and a wall clock that grew while both held still is contention.
	println!("Walk: {:?}", Each.Walked);

	println!("Compile: {:?}", Each.Compiled);

	println!("Per-file sum: {:?}", Each.Totals.Elapsed);

	println!("Lock wait: {:?}", Each.Totals.Waiting);

	println!("Wall: {:?}\n", Each.Started.elapsed());

	#[cfg(feature = "Console")]
	{
		let FailedCount = Each.Failed;

		let FilesAttr = Each.FileCount.to_string();

		let FailedAttr = FailedCount.to_string();

		let ErrorText = match FailedCount {
			0 => None,

			_ => Some(format!("{} file(s) failed", FailedCount)),
		};

		let Summary = match ErrorText.as_deref() {
			Some(Why) => {
				format!("rest.compile {} files, {}", Each.FileCount, Why)
			},

			None => format!("rest.compile {} files, 0 failed", Each.FileCount),
		};

		Console::Telemetry::Span(
			"rest.compile",

			"rest",

			Each.Telemetry_Start,

			Console::Telemetry::Timestamp(),

			&[
				("rest.files", FilesAttr.as_str()),

				("rest.failed", FailedAttr.as_str()),

				(
					"rest.parallel",

					match Each.Parallel {
						true => "true",

						false => "false",
					},
				),
			],

			ErrorText.as_deref(),
		);

		Console::Telemetry::Log(
			&Summary,

			"rest",

			match FailedCount {
				0 => "info",

				_ => "error",
			},

			&[
				("rest.files", FilesAttr.as_str()),

				("rest.failed", FailedAttr.as_str()),
			],
		);
	}
}
