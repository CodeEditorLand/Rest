//! # Policy::Schema::Tests: behavior and law checks for the Rest policy tables
//!
//! ## Contract
//!
//! - `Assert_Valid::Fn`: asserts every `Common::Notice::Container` row set is
//!   non-empty, has a non-zero count and validates through its Kind hook.
//! - `Policy_Tables_Project_To_Valid_Containers::Fn`: every policy table
//!   projection returns valid Container rows; `Rewrite::OwnedModule::Of`
//!   returns no unknown-owner rows and at least one Worker row.
//! - `Invalid_Policy_Rows_Are_Rejected::Fn`: malformed rows for every table
//!   family are rejected by the Kind validation hook (negative controls).
//! - `Law_Policy_*`: one `Define_Rest_Law_Test!` law leaf per table family
//!   (typed schema, unique identity, non-parallel roots), preserving the
//!   TestStage gate on the Test tables.
//! - `Product_Replacements_Use_Generated_Product_Identity::Fn`: product
//!   replacement right-hand sides use the generated ProductIdentity owner.
//!
//! ## Limits
//!
//! - Tests use the authored Rest tables only; they write no repository
//!   artifact.

mod Assert_Valid;

mod Policy_Tables_Project_To_Valid_Containers;

mod Invalid_Policy_Rows_Are_Rejected;

mod Law_Policy_BuiltInOmission;

mod Law_Policy_ModulePrune;

mod Law_Policy_ModulePlatform;

mod Law_Policy_ReachTopic;

mod Law_Policy_LeanDelta;

mod Law_Policy_TelemetryHost;

mod Law_Policy_TelemetrySubpath;

mod Law_Policy_ServiceWorkerEdit;

mod Law_Policy_ExtensionEntrySource;

mod Law_Policy_ProductReplacement;

mod Law_Policy_ServerService;

mod Law_Policy_ServerExclude;

mod Law_Policy_PayloadDisabled;

mod Law_Policy_RewriteOwnedModule;

mod Law_Policy_TestHarnessFile;

mod Law_Policy_TestFixture;

mod Law_Policy_TestPackage;

mod Law_Policy_TestExtensionPackage;

mod Law_Policy_TestCompile;

mod Law_Policy_TestSuite;

mod Law_Policy_TestCarry;

mod Law_Policy_TestRunner;

mod Law_Policy_ExcludeFamily;

mod Product_Replacements_Use_Generated_Product_Identity;
