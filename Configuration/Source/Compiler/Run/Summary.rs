//! # Compiler::Run::Summary: the totals a build prints, and its telemetry
//!
//! ## What this is
//!
//! The one place the compile's numbers are rendered: total processed,
//! successful, failed, the elapsed times per phase, and - under the `Console`
//! feature - the `rest.compile` span and log entry.
//!
//! ## Why it exists
//!
//! The totals come from the compiler's own `Metric`, so a file that failed is
//! counted once. Keeping the rendering here means a second summary site is
//! visible as a second call.
//!
//! ## What it refuses
//!
//! - A decomposition of the per-file sum: under `Parallel` the sum counts every
//!   worker's span at once, so it can exceed the wall clock; the four numbers
//!   are reported raw to separate which phase moved.
//! - A success message for a failed run: the log entry's level follows the
//!   failure count.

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

	/// When the run started, for the telemetry span.
	#[cfg(feature = "Console")]
	pub Telemetry_Start:u64,
}

/// Print the compilation summary and record the telemetry span.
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
