//! # Bundle::Rolldown::Tests: one bundle request whose target can be changed per assertion

use super::BundleRolldown;
use crate::Configuration;

/// One bundle request whose target can be changed per assertion.
fn Request(
	Entry: &std::path::Path,

	Out: &std::path::Path,

	Target: &str,
) -> Configuration::Stage::Bundle::StageBundleRow {
	let mut Config = Configuration::Stage::Bundle::StageBundleRow::default();

	Config.Entries = vec![Entry.to_string_lossy().to_string()];

	Config.OutputDir = Out.to_string_lossy().to_string();

	Config.OutputFile = "{name}.js".to_string();

	Config.Format = "esmodule".to_string();

	Config.Platform = "browser".to_string();

	Config.SourceMap = false;

	Config.Target = Target.to_string();

	Config
}

/// The configured target lowers syntax OXC can lower for that environment:
/// `es2015` output no longer carries optional chaining or nullish coalescing.
#[test]
fn rolldown_lowers_to_the_configured_target() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Entry = Directory.path().join("entry.js");

	std::fs::write(
		&Entry,
		"export const Read = (value) => value?.item ?? 'none';\n",
	)
	.expect("write entry");

	let Out = Directory.path().join("out");

	let Outcome = BundleRolldown::Fn()
		.Build(&Request(&Entry, &Out, "es2015"))
		.expect("es2015 bundle");

	let Code = std::fs::read_to_string(&Outcome.BundledFiles[0])
		.expect("read bundled file");

	assert!(
		!Code.contains("?."),
		"target es2015 left optional chaining in the output: {Code}"
	);

	assert!(
		!Code.contains("??"),
		"target es2015 left nullish coalescing in the output: {Code}"
	);
}

/// An unknown target spelling is refused instead of silently emitting the
/// default target's output.
#[test]
fn rolldown_refuses_an_unknown_target() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Entry = Directory.path().join("entry.js");

	std::fs::write(&Entry, "export const Value = 1;\n").expect("write entry");

	assert!(
		BundleRolldown::Fn()
			.Build(&Request(
				&Entry,
				&Directory.path().join("out"),
				"not-a-target"
			))
			.is_err(),
		"an unknown target must be refused"
	);
}
