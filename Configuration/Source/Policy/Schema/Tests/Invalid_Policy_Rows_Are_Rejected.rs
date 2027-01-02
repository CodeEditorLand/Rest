//! # Policy::Schema::Tests::Invalid_Policy_Rows_Are_Rejected: invalid policy rows are rejected by the Kind validation hook

#[test]
fn Fn() {
	use Common::Notice::Kind as _;

	assert!(
		BuiltInOmissionKind::Validate(
			&crate::Exclude::BuiltIn::Entry {
				Directory: "",

				Decision: crate::Exclude::BuiltIn::Decision::Proprietary,

				Capability: "chat",

				Reason: "test",
			}
		)
		.is_err()
	);

	assert!(ModulePruneKind::Validate(&("", "reason")).is_err());

	assert!(LeanDeltaKind::Validate(&("Feature", &[])).is_err());

	assert!(TelemetryHostKind::Validate(&("same", "same")).is_err());

	assert!(
		ProductReplacementKind::Validate(&(
			"same",
			"same".to_string()
		))
		.is_err()
	);

	assert!(
		PayloadDisabledKind::Validate(&("PartZIndex", "")).is_err()
	);

	assert!(
		RewriteOwnedModuleKind::Validate(&(
			"Worker",
			"../escape.js"
		))
		.is_err()
	);

	assert!(
		ExcludeFamilyKind::Validate(
			&crate::Exclude::Exclusion::ExcludeExclusion {
				Identity: "Electron",
				Kind: crate::Exclude::Kind::ExcludeKindEnum::Path,
				Patterns: &[],
			}
		)
		.is_err()
	);

	#[cfg(feature = "TestStage")]
	assert!(TestHarnessFileKind::Validate(&"").is_err());

	#[cfg(feature = "TestStage")]
	assert!(TestRunnerKind::Validate(&"").is_err());

	#[cfg(feature = "TestStage")]
	assert!(
		TestFixtureKind::Validate(
			&crate::Test::Stage::Runtime::Fixture {
				Directory: false,
				Path: "",
			}
		)
		.is_err()
	);

	#[cfg(feature = "TestStage")]
	assert!(
		TestPackageKind::Validate(
			&crate::Test::Stage::Runtime::Package {
				Allow_Drift: false,
				Modules: &[],
				Name: "mocha",
				Requested: "^10.8.2",
			}
		)
		.is_err()
	);

	#[cfg(feature = "TestStage")]
	assert!(
		TestCompileKind::Validate(
			&crate::Test::Build::Extension::Catalog::Compile::Struct {
				Escape: &[],
				Extension: "git",
				ID: "",
				Output: "out",
				Skip: &[],
				Source: "src",
			}
		)
		.is_err()
	);

	#[cfg(feature = "TestStage")]
	assert!(
		TestSuiteKind::Validate(
			&crate::Test::Build::Extension::Catalog::Suite::Struct {
				Compile: "git",
				Development_Path: "extensions/git",
				Extension: "git",
				ID: "git",
				Test_Prefix: "",
				Tests_Path: "",
				Workspace: None,
			}
		)
		.is_err()
	);

	#[cfg(feature = "TestStage")]
	assert!(
		TestCarryKind::Validate(
			&crate::Test::Build::Extension::Catalog::Carry::Struct {
				Directory: false,
				Source: "",
			}
		)
		.is_err()
	);
}

use crate::Policy::Schema::{
	Exclude::{
		BuiltInOmission::Kind::Struct as BuiltInOmissionKind,
		Family::Kind::Struct as ExcludeFamilyKind,
	},
	Packaging::{
		LeanDelta::Kind::Struct as LeanDeltaKind,
		ModulePrune::Kind::Struct as ModulePruneKind,
	},
	Product::Replacement::Kind::Struct as ProductReplacementKind,
	Rewrite::{
		OwnedModule::Kind::Struct as RewriteOwnedModuleKind,
		PayloadDisabled::Kind::Struct as PayloadDisabledKind,
	},
	Telemetry::Host::Kind::Struct as TelemetryHostKind,
};

#[cfg(feature = "TestStage")]
use crate::Policy::Schema::Test::{
	Carry::Kind::Struct as TestCarryKind,
	Compile::Kind::Struct as TestCompileKind,
	Fixture::Kind::Struct as TestFixtureKind,
	HarnessFile::Kind::Struct as TestHarnessFileKind,
	Package::Kind::Struct as TestPackageKind,
	Runner::Kind::Struct as TestRunnerKind,
	Suite::Kind::Struct as TestSuiteKind,
};
