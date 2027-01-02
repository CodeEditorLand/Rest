//! # Compiler::Stage::Compile::Tests: a failed compile increments `Metric.Error` and leaves the success totals alone; a following success increments `Count` and leaves `Error` unchanged

use crate::{Compiler, Configuration};

/// A failed compile increments `Metric.Error` and leaves the success totals
/// alone; a following successful compile increments `Count` and leaves
/// `Error` where it was.
#[test]
fn failed_compile_increments_error_total_and_success_does_not() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Compiler = Compiler::RestCompiler::Fn(
		Configuration::Request::Compiler::RequestCompilerRow::default(),
	);

	let Output = Directory.path().join("out.js");

	assert!(
		Compiler
			.Compile("bad.ts", "export const = ;".to_string(), &Output)
			.is_err(),
		"invalid source must fail"
	);

	{
		let Totals = Compiler.Metric.lock().unwrap();

		assert_eq!(Totals.Error, 1, "failed compile is counted as an error");

		assert_eq!(Totals.Count, 0, "failed compile is not counted as success");
	}

	let Good = Compiler.Compile(
		"good.ts",
		"export const Value: number = 1;".to_string(),
		&Output,
	);

	assert!(Good.is_ok(), "valid source must compile: {Good:?}");

	let Totals = Compiler.Metric.lock().unwrap();

	assert_eq!(Totals.Error, 1, "a successful compile adds no error");

	assert_eq!(Totals.Count, 1, "a successful compile is counted");

	assert!(Output.is_file(), "the successful compile wrote its output");
}
