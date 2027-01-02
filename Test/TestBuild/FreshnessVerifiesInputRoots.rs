//! # Test::TestBuild::FreshnessVerifiesInputRoots: generator-aware certificate freshness re-hashes real input files after edits
//!
//! Generator-aware certificate freshness re-hashes real input files: a source
//! edit after assembly is a `StaleInput`, a wrong config section is a
//! `StaleInput`, a harness asset edit is a `StaleInput`, and restoring the
//! bytes makes the certificate fresh again.

use LibraryRest::Test::{
	Build::{Artifact, Program, Run},
	Stage::Harness,
};

use super::Support;

fn Verify(
	Target: &std::path::Path,

	Certificate: &Hosted::Derivation::Certificate,

	Source: &std::path::Path,

	Harness_Root: &std::path::Path,

	Config_Digest: &str,

	Defines_Digest: &str,
) -> Vec<Hosted::Certificate::Problem> {
	let Target_Text = Target.to_string_lossy().into_owned();

	let Source_Text = Source.to_string_lossy().into_owned();

	Artifact::Verify_Freshness(
		Certificate,
		&Target_Text,
		&Source_Text,
		Harness_Root,
		Config_Digest,
		Defines_Digest,
	)
}

#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Support::Synthetic_Upstream(Root);

	let Target = Root.join("Target");

	let Dependency = Upstream.to_string_lossy().into_owned();

	let Target_Text = Target.to_string_lossy().into_owned();

	let Selected = vec!["vs/x/test".to_string()];

	let Summary = Run::Fn_With(
		&Target_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("build-time test import");

	let Source = Upstream.join("src");

	let Certificate = Hosted::Certificate::Read(
		&Target,
		Program::Certificate_Relative_Target,
	)
	.expect("certificate parses");

	// A private copy of the harness source lets the test edit one asset
	// without touching the repository.
	let Harness_Copy = Root.join("Harness");

	for &Name in Harness::Files {
		let From = Harness::Source().join(Name);

		let To = Harness_Copy.join(Name);

		if let Some(Parent) = To.parent() {
			std::fs::create_dir_all(Parent).expect("harness parent");
		}

		std::fs::copy(&From, &To).expect("harness copy");
	}

	let Clean = Verify(
		&Target,
		&Certificate,
		&Source,
		&Harness_Copy,
		&Summary.Config_Digest,
		&Summary.Defines_Digest,
	);

	assert!(Clean.is_empty(), "{Clean:?}");

	// A real source edit after assembly is detected as a stale input.
	Support::Write(
		&Upstream,
		"src/vs/x/test/common/helper.ts",
		"export const H: number = 2;\n",
	);

	let Stale_Source = Verify(
		&Target,
		&Certificate,
		&Source,
		&Harness_Copy,
		&Summary.Config_Digest,
		&Summary.Defines_Digest,
	);

	assert!(
		Stale_Source.iter().any(|Each| {
			Each.Code == "StaleInput"
				&& Each.Path == "vs/x/test/common/helper.ts"
		}),
		"{Stale_Source:?}"
	);

	// A drifted harness asset in the harness source is detected too.
	let Mocha = Harness_Copy.join("vendor/mocha.js");

	let Original = std::fs::read(&Mocha).expect("mocha");

	std::fs::write(&Mocha, b"// drifted mocha\n").expect("drift mocha");

	let Stale_Harness = Verify(
		&Target,
		&Certificate,
		&Source,
		&Harness_Copy,
		&Summary.Config_Digest,
		&Summary.Defines_Digest,
	);

	assert!(
		Stale_Harness.iter().any(|Each| {
			Each.Code == "StaleInput" && Each.Path == "harness/vendor/mocha.js"
		}),
		"{Stale_Harness:?}"
	);

	std::fs::write(&Mocha, &Original).expect("restore mocha");

	// The synthesized config section is compared with the recomputed digest.
	let Stale_Config = Verify(
		&Target,
		&Certificate,
		&Source,
		&Harness_Copy,
		"not-the-config-digest",
		&Summary.Defines_Digest,
	);

	assert!(
		Stale_Config.iter().any(|Each| {
			Each.Code == "StaleInput" && Each.Path == "config/compiler"
		}),
		"{Stale_Config:?}"
	);

	// Restoring the source makes the input rows fresh again.
	Support::Write(
		&Upstream,
		"src/vs/x/test/common/helper.ts",
		"export const H: number = 1;\n",
	);

	let Restored = Verify(
		&Target,
		&Certificate,
		&Source,
		&Harness_Copy,
		&Summary.Config_Digest,
		&Summary.Defines_Digest,
	);

	assert!(Restored.is_empty(), "{Restored:?}");
}
