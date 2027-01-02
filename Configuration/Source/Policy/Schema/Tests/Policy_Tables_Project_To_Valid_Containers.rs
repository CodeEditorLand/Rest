//! # Policy::Schema::Tests::Policy_Tables_Project_To_Valid_Containers: every policy table projects to valid non-empty Container rows

#[test]
fn Fn() {
	Assert_Valid(BuiltInOmission_Containers());

	Assert_Valid(ModulePrune_Containers());

	Assert_Valid(ModulePlatform_Containers());

	Assert_Valid(ReachTopic_Containers());

	Assert_Valid(LeanDelta_Containers());

	Assert_Valid(TelemetryHost_Containers());

	Assert_Valid(TelemetrySubpath_Containers());

	Assert_Valid(ServiceWorkerEdit_Containers());

	Assert_Valid(ExtensionEntrySource_Containers());

	Assert_Valid(ProductReplacement_Containers());

	Assert_Valid(ServerService_Containers());

	Assert_Valid(ServerExclude_Containers());

	Assert_Valid(ExcludeFamily_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestHarnessFile_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestFixture_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestPackage_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestExtensionPackage_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestCompile_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestSuite_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestCarry_Containers());

	#[cfg(feature = "TestStage")]
	Assert_Valid(TestRunner_Containers());

	Assert_Valid(PayloadDisabled_Containers());

	Assert_Valid(RewriteOwnedModule_Containers());

	assert!(RewriteOwnedModule_Of("Unknown").is_empty());

	assert!(!RewriteOwnedModule_Of("Worker").is_empty());
}

use super::Assert_Valid::Fn as Assert_Valid;

use crate::Policy::Schema::{
	Exclude::{
		BuiltInOmission::Containers::Fn as BuiltInOmission_Containers,
		Family::Containers::Fn as ExcludeFamily_Containers,
	},
	Extension::EntrySource::Containers::Fn as ExtensionEntrySource_Containers,
	Packaging::{
		LeanDelta::Containers::Fn as LeanDelta_Containers,
		ModulePlatform::Containers::Fn as ModulePlatform_Containers,
		ModulePrune::Containers::Fn as ModulePrune_Containers,
	},
	Product::Replacement::Containers::Fn as ProductReplacement_Containers,
	Research::ReachTopic::Containers::Fn as ReachTopic_Containers,
	Rewrite::{
		OwnedModule::{
			Containers::Fn as RewriteOwnedModule_Containers,
			Of::Fn as RewriteOwnedModule_Of,
		},
		PayloadDisabled::Containers::Fn as PayloadDisabled_Containers,
	},
	Server::{
		Exclude::Containers::Fn as ServerExclude_Containers,
		Service::Containers::Fn as ServerService_Containers,
	},
	Telemetry::{
		Host::Containers::Fn as TelemetryHost_Containers,
		Subpath::Containers::Fn as TelemetrySubpath_Containers,
	},
	Webview::ServiceWorkerEdit::Containers::Fn as ServiceWorkerEdit_Containers,
};

#[cfg(feature = "TestStage")]
use crate::Policy::Schema::Test::{
	Carry::Containers::Fn as TestCarry_Containers,
	Compile::Containers::Fn as TestCompile_Containers,
	Fixture::Containers::Fn as TestFixture_Containers,
	HarnessFile::Containers::Fn as TestHarnessFile_Containers,
	Package::{
		Containers::Fn as TestPackage_Containers,
		Extension::Fn as TestExtensionPackage_Containers,
	},
	Runner::Containers::Fn as TestRunner_Containers,
	Suite::Containers::Fn as TestSuite_Containers,
};
