//! # Policy::Schema: Rest-authored product, packaging and rewrite policy tables as Schema + Instance<S: Schema>
//!
//! ## Contract
//!
//! - Every Rest-authored policy table (built-in omission decisions, module prune
//!   patterns, prebuilt platform names, reach topics, lean deltas, telemetry
//!   host/subpath rewrites, webview service-worker edits, extension entry
//!   overrides, product identity replacements, server service tokens, server
//!   gate exclusions and the authored Test harness fixture/compile/suite/package
//!   tables) is a `Common::Surface::Schema::Schema` implementation
//!   whose `Row` is the existing table row (no parallel row type or table).
//! - `*_Instances()` wrap the existing rows as
//!   `Common::Surface::Schema::Instance<S>` (the single generic primitive) with
//!   a `Policy` row (`Guard = "Policy"`, `Scope = "Global"`) and `Provenance`
//!   naming the owning Rest module; callers collect them in
//!   `Common::Surface::Schema::Catalog<S>` and validate/measure through the
//!   shared `Contract`/`Catalog` owners.
//! - Authored product/packaging policy owners stay authoritative: this module
//!   projects them, never duplicates or removes them. `Exclude::BuiltIn`,
//!   `Modules::Prune`, `Reach::Explore::Classify::Topics`,
//!   `Server::Gate::Lean`, `Rewrite::Pass::Telemetry::{Hosts,Subpaths}`,
//!   `Rewrite::Shapes::Webview::Patch::Service_Worker_Edits`,
//!   `Rewrite::Shapes::Product::Replacements`, `Extension::Browser::ENTRY_SOURCES`,
//!   `Modules::Platforms`, `Server::Product::Services` and
//!   `Server::Gate::Exclude` remain the one authored table each; disabled
//!   payloads (`PayloadDisabledSchema`) and rewrite-owned module paths
//!   (`RewriteOwnedModuleSchema`) are projected here so `Payload_Table` and
//!   `Owned_Modules` read typed rows instead of raw hand const lists.
//! - `MUST NOT` read files, author rows or duplicate a Store family; consumers
//!   pass the rows they already read from the owning Rest modules.
//!
//! ## Limits
//!
//! - In-memory schema/instance projection only; redb rows and generated
//!   projections stay with `Store::Derived`/`Maintain` codegen.
//! - Product identity replacement right-hand sides are derived from the
//!   generated `Common::Generated::ProductIdentity` projection, not authored here.

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

fn Provenance_Of(Generator:&str) -> Provenance::Struct {
	Provenance::Struct {
		Generator:Generator.to_string(),

		Upstream_Version:String::new(),

		Upstream_Digest:String::new(),

		Certificate:String::new(),
	}
}

fn Policy_Of(Capability:&str, Tier:&str) -> Policy::Struct {
	Policy::Struct {
		Reply:String::new(),

		Effect:String::new(),

		Guard:String::from("Policy"),

		Scope:String::from("Global"),

		Capability:Capability.to_string(),

		Tier:Tier.to_string(),
	}
}

/// The typed shipping decision for each omitted upstream built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuiltInOmissionSchema;

impl Kind for BuiltInOmissionSchema {
	type Row = crate::Exclude::BuiltIn::Entry;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for BuiltInOmissionSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestBuiltInOmission";

	fn Columns() -> &'static [&'static str] {
		&["Directory", "Decision", "Capability", "Reason"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Directory.trim().is_empty()
			|| Row.Capability.trim().is_empty()
			|| Row.Reason.trim().is_empty()
		{
			return Err(String::from(
				"built-in omission row needs directory, capability and reason",
			));
		}

		if Row.Directory.starts_with('/') {
			return Err(format!(
				"built-in omission directory `{}` must not start with '/'",
				Row.Directory
			));
		}

		match Row.Decision {
			crate::Exclude::BuiltIn::Decision::Blocked { Dependency }
				if Dependency.trim().is_empty() =>
			{
				Err(String::from(
					"blocked built-in omission needs a dependency closure",
				))
			},

			_ => Ok(()),
		}
	}
}

/// Wrap every built-in omission decision as an `Instance<BuiltInOmissionSchema>`.
pub fn BuiltInOmission_Instances() -> Vec<Instance<BuiltInOmissionSchema>> {
	crate::Exclude::BuiltIn::Entries
		.iter()
		.map(|Entry| {
			Instance::With_Policy(
				format!("BuiltInOmission@{}", Entry.Directory),

				*Entry,

				Policy_Of(Entry.Capability, "All"),

				Provenance_Of("Rest.Exclude.BuiltIn"),
			)
		})
		.collect()
}

/// The path patterns a placed package never needs at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModulePruneSchema;

impl Kind for ModulePruneSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ModulePruneSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestModulePrune";

	fn Columns() -> &'static [&'static str] {
		&["Pattern", "Reason"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from("module prune row needs a pattern and reason"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every module prune pattern as an `Instance<ModulePruneSchema>`.
pub fn ModulePrune_Instances() -> Vec<Instance<ModulePruneSchema>> {
	crate::Modules::Prune::Const
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("ModulePrune@{}", Row.0),

				*Row,

				Policy_Of("Packaging", "All"),

				Provenance_Of("Rest.Modules.Prune"),
			)
		})
		.collect()
}

/// Platform directory names a prebuilt package can ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModulePlatformSchema;

impl Kind for ModulePlatformSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ModulePlatformSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestModulePlatform";

	fn Columns() -> &'static [&'static str] {
		&["Platform"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("module platform row needs a platform name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every prebuilt platform name as an `Instance<ModulePlatformSchema>`.
pub fn ModulePlatform_Instances() -> Vec<Instance<ModulePlatformSchema>> {
	crate::Modules::Platforms::Const
		.iter()
		.map(|Platform| {
			Instance::With_Policy(
				format!("ModulePlatform@{}", Platform),

				*Platform,

				Policy_Of("Packaging", "All"),

				Provenance_Of("Rest.Modules.Platforms"),
			)
		})
		.collect()
}

/// Process topics and their seed module for source-tree exploration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReachTopicSchema;

impl Kind for ReachTopicSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ReachTopicSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestReachTopic";

	fn Columns() -> &'static [&'static str] {
		&["Topic", "Seed"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from("reach topic row needs a topic and seed module"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every reach topic as an `Instance<ReachTopicSchema>`.
pub fn ReachTopic_Instances() -> Vec<Instance<ReachTopicSchema>> {
	crate::Reach::Explore::Classify::Topics::Const
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("ReachTopic@{}", Row.0),

				*Row,

				Policy_Of("Research", "All"),

				Provenance_Of("Rest.Reach.Explore.Classify.Topics"),
			)
		})
		.collect()
}

/// Named lean deltas: optional packages a variant may drop by feature name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LeanDeltaSchema;

impl Kind for LeanDeltaSchema {
	type Row = (&'static str, &'static [&'static str]);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for LeanDeltaSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestLeanDelta";

	fn Columns() -> &'static [&'static str] {
		&["Feature", "Packages"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.is_empty() {
			return Err(String::from(
				"lean delta row needs a feature name and at least one package",
			));
		}

		if Row.1.iter().any(|Each| Each.trim().is_empty()) {
			return Err(format!(
				"lean delta `{}` contains an empty package name",
				Row.0
			));
		}

		Ok(())
	}
}

/// Wrap every lean delta as an `Instance<LeanDeltaSchema>`.
pub fn LeanDelta_Instances() -> Vec<Instance<LeanDeltaSchema>> {
	crate::Server::Gate::Lean::Const
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("LeanDelta@{}", Row.0),

				*Row,

				Policy_Of("Packaging", "All"),

				Provenance_Of("Rest.Server.Gate.Lean"),
			)
		})
		.collect()
}

/// Endpoint host literals the telemetry rewrite replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TelemetryHostSchema;

impl Kind for TelemetryHostSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TelemetryHostSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTelemetryHost";

	fn Columns() -> &'static [&'static str] {
		&["From", "To"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1 {
			Err(String::from(
				"telemetry host row needs two distinct non-empty endpoints",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every telemetry host rewrite as an `Instance<TelemetryHostSchema>`.
pub fn TelemetryHost_Instances() -> Vec<Instance<TelemetryHostSchema>> {
	crate::Rewrite::Pass::Telemetry::Hosts::Const
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TelemetryHost@{}", Row.0),

				*Row,

				Policy_Of("Telemetry", "All"),

				Provenance_Of("Rest.Rewrite.Pass.Telemetry.Hosts"),
			)
		})
		.collect()
}

/// 1DS browser bundle subpaths the telemetry rewrite repairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TelemetrySubpathSchema;

impl Kind for TelemetrySubpathSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TelemetrySubpathSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTelemetrySubpath";

	fn Columns() -> &'static [&'static str] {
		&["From", "To"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1 {
			Err(String::from(
				"telemetry subpath row needs two distinct non-empty subpaths",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every telemetry subpath rewrite as an `Instance<TelemetrySubpathSchema>`.
pub fn TelemetrySubpath_Instances() -> Vec<Instance<TelemetrySubpathSchema>> {
	crate::Rewrite::Pass::Telemetry::Subpaths::Const
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TelemetrySubpath@{}", Row.0),

				*Row,

				Policy_Of("Telemetry", "All"),

				Provenance_Of("Rest.Rewrite.Pass.Telemetry.Subpaths"),
			)
		})
		.collect()
}

/// Anchored rewrites of the upstream webview service-worker patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServiceWorkerEditSchema;

impl Kind for ServiceWorkerEditSchema {
	type Row = (&'static str, &'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ServiceWorkerEditSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestServiceWorkerEdit";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Anchor", "Replacement"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty()
			|| Row.1.trim().is_empty()
			|| Row.2.trim().is_empty()
		{
			Err(String::from(
				"service-worker edit row needs a name, anchor and replacement",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every service-worker edit as an `Instance<ServiceWorkerEditSchema>`.
pub fn ServiceWorkerEdit_Instances() -> Vec<Instance<ServiceWorkerEditSchema>> {
	crate::Rewrite::Shapes::Webview::Patch::Service_Worker_Edits::Const
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("ServiceWorkerEdit@{}", Row.0),

				*Row,

				Policy_Of("Webview", "All"),

				Provenance_Of("Rest.Rewrite.Shapes.Webview.Patch.Service_Worker_Edits"),
			)
		})
		.collect()
}

/// Manifest browser entries whose emitted bundle name differs from the source module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExtensionEntrySourceSchema;

impl Kind for ExtensionEntrySourceSchema {
	type Row = (&'static str, &'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ExtensionEntrySourceSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestExtensionEntrySource";

	fn Columns() -> &'static [&'static str] {
		&["Extension", "ManifestEntry", "SourceModule"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty()
			|| Row.1.trim().is_empty()
			|| Row.2.trim().is_empty()
		{
			Err(String::from(
				"extension entry source row needs extension, manifest entry and source module",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every extension entry-source override as an `Instance<ExtensionEntrySourceSchema>`.
pub fn ExtensionEntrySource_Instances() -> Vec<Instance<ExtensionEntrySourceSchema>> {
	crate::Extension::Browser::ENTRY_SOURCES
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("ExtensionEntrySource@{}", Row.0),

				*Row,

				Policy_Of("Extension", "All"),

				Provenance_Of("Rest.Extension.Browser.ENTRY_SOURCES"),
			)
		})
		.collect()
}

/// Product identity replacements derived from `Common::Generated::ProductIdentity`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProductReplacementSchema;

impl Kind for ProductReplacementSchema {
	type Row = (&'static str, String);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ProductReplacementSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestProductReplacement";

	fn Columns() -> &'static [&'static str] {
		&["From", "To"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1 {
			Err(String::from(
				"product replacement row needs two distinct non-empty identities",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every product identity replacement as an `Instance<ProductReplacementSchema>`.
pub fn ProductReplacement_Instances() -> Vec<Instance<ProductReplacementSchema>> {
	crate::Rewrite::Shapes::Product::Replacements::Pairs()
		.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("ProductReplacement@{}", Row.0),

				Row,

				Policy_Of("Product", "All"),

				Provenance_Of("Rest.Rewrite.Shapes.Product.Replacements"),
			)
		})
		.collect()
}

/// Server service tokens the whole-tree apply pass may materialise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServerServiceSchema;

impl Kind for ServerServiceSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ServerServiceSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestServerService";

	fn Columns() -> &'static [&'static str] {
		&["Service"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("server service row needs a service token"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every server service token as an `Instance<ServerServiceSchema>`.
pub fn ServerService_Instances() -> Vec<Instance<ServerServiceSchema>> {
	crate::Server::Product::Services::Const
		.iter()
		.map(|Service| {
			Instance::With_Policy(
				format!("ServerService@{}", Service),

				*Service,

				Policy_Of("Server", "All"),

				Provenance_Of("Rest.Server.Product.Services"),
			)
		})
		.collect()
}

/// Path fragments the server compile skips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServerExcludeSchema;

impl Kind for ServerExcludeSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ServerExcludeSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestServerExclude";

	fn Columns() -> &'static [&'static str] {
		&["Fragment"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("server exclude row needs a path fragment"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every server gate exclusion fragment as an `Instance<ServerExcludeSchema>`.
pub fn ServerExclude_Instances() -> Vec<Instance<ServerExcludeSchema>> {
	crate::Server::Gate::Exclude::Const
		.iter()
		.map(|Fragment| {
			Instance::With_Policy(
				format!("ServerExclude@{}", Fragment),

				*Fragment,

				Policy_Of("Server", "All"),

				Provenance_Of("Rest.Server.Gate.Exclude"),
			)
		})
		.collect()
}

/// Payload names temporarily disabled without deleting their definitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PayloadDisabledSchema;

impl Kind for PayloadDisabledSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for PayloadDisabledSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestPayloadDisabled";

	fn Columns() -> &'static [&'static str] {
		&["Payload", "Reason"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from(
				"disabled payload row needs a payload name and reason",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every disabled payload as an `Instance<PayloadDisabledSchema>`.
pub fn PayloadDisabled_Instances() -> Vec<Instance<PayloadDisabledSchema>> {
	vec![Instance::With_Policy(
		String::from("PayloadDisabled@PartZIndex"),

		(
			"PartZIndex",

			"the injected z-index ladder broke workbench layering: HTML .monaco-action-bar menus rendered behind the workbench; remove this row to re-enable the preserved PartZIndex payload",
		),

		Policy_Of("Workbench", "All"),

		Provenance_Of("Rest.Rewrite.Shapes.Payload.Table.Payload_Table"),
	)]
}

/// Names of the payloads temporarily disabled by policy.
pub fn PayloadDisabled_Names() -> Vec<&'static str> {
	PayloadDisabled_Instances()
		.into_iter()
		.map(|Each| Each.Row.0)
		.collect()
}

/// Tree-relative modules the resource rewrites own (live-watch recompile map).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RewriteOwnedModuleSchema;

impl Kind for RewriteOwnedModuleSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for RewriteOwnedModuleSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestRewriteOwnedModule";

	fn Columns() -> &'static [&'static str] {
		&["Owner", "Module"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			return Err(String::from(
				"rewrite-owned module row needs an owner and module",
			));
		}

		if Row.1.starts_with('/')
			|| Row.1
				.split('/')
				.any(|Segment| Segment.is_empty() || Segment == "..")
		{
			return Err(format!(
				"rewrite-owned module `{}` must be a contained tree-relative path",
				Row.1
			));
		}

		Ok(())
	}
}

/// Wrap every rewrite-owned module as an `Instance<RewriteOwnedModuleSchema>`.
pub fn RewriteOwnedModule_Instances() -> Vec<Instance<RewriteOwnedModuleSchema>> {
	let Rows:[(&'static str, &'static str); 9] = [
		("Icon", "vs/platform/theme/browser/iconsStyleSheet.js"),
		("Icon", "vs/workbench/services/themes/browser/fileIconThemeData.js"),
		("Worker", "vs/editor/browser/services/editorWorkerService.js"),
		(
			"Worker",
			"vs/platform/profiling/electron-browser/profileAnalysisWorkerService.js",
		),
		(
			"Worker",
			"vs/workbench/contrib/mediaPreview/browser/imageViewer.js",
		),
		(
			"Worker",
			"vs/workbench/contrib/notebook/browser/services/notebookWorkerServiceImpl.js",
		),
		(
			"Worker",
			"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
		),
		(
			"Worker",
			"vs/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl.js",
		),
		(
			"Worker",
			"vs/workbench/services/textMate/browser/backgroundTokenization/threadedBackgroundTokenizerFactory.js",
		),
	];

	Rows.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("RewriteOwnedModule@{}:{}", Row.0, Row.1),

				Row,

				Policy_Of("Rewrite", "All"),

				Provenance_Of("Rest.Rewrite.Resource"),
			)
		})
		.collect()
}

/// Tree-relative modules owned by one rewrite family, from the schema rows.
pub fn RewriteOwnedModule_Of(Owner:&str) -> Vec<String> {
	RewriteOwnedModule_Instances()
		.into_iter()
		.filter(|Each| Each.Row.0 == Owner)
		.map(|Each| String::from(Each.Row.1))
		.collect()
}

/// The harness files staged into `<Out>/vs/land-test/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestHarnessFileSchema;

impl Kind for TestHarnessFileSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestHarnessFileSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestHarnessFile";

	fn Columns() -> &'static [&'static str] { &["File"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("test harness file row needs a file name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every staged harness file as an `Instance<TestHarnessFileSchema>`.
pub fn TestHarnessFile_Instances() -> Vec<Instance<TestHarnessFileSchema>> {
	crate::Test::Stage::Harness::Files
		.iter()
		.map(|File| {
			Instance::With_Policy(
				format!("TestHarnessFile@{File}"),

				*File,

				Policy_Of("TestHarness", "Test"),

				Provenance_Of("Rest.Test.Stage.Harness"),
			)
		})
		.collect()
}

/// One curated read-only upstream source fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestFixtureSchema;

impl Kind for TestFixtureSchema {
	type Row = crate::Test::Stage::Runtime::Fixture;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestFixtureSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestFixture";

	fn Columns() -> &'static [&'static str] { &["Path", "Directory"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Path.trim().is_empty() {
			Err(String::from("test fixture row needs a path"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every curated source fixture as an `Instance<TestFixtureSchema>`.
pub fn TestFixture_Instances() -> Vec<Instance<TestFixtureSchema>> {
	crate::Test::Stage::Runtime::Fixtures
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TestFixture@{}", Row.Path),

				*Row,

				Policy_Of("TestFixture", "Test"),

				Provenance_Of("Rest.Test.Stage.Runtime"),
			)
		})
		.collect()
}

/// One upstream test-only package and the modules that need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestPackageSchema;

impl Kind for TestPackageSchema {
	type Row = crate::Test::Stage::Runtime::Package;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestPackageSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestPackage";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Requested", "Modules", "AllowDrift"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Name.trim().is_empty()
			|| Row.Requested.trim().is_empty()
			|| Row.Modules.is_empty()
		{
			Err(String::from(
				"test package row needs name, requested range and at least one module",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every Node-lane test package as an `Instance<TestPackageSchema>`.
pub fn TestPackage_Instances() -> Vec<Instance<TestPackageSchema>> {
	crate::Test::Stage::Runtime::Packages
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TestPackage@{}", Row.Name),

				*Row,

				Policy_Of("TestPackage", "Test"),

				Provenance_Of("Rest.Test.Stage.Runtime"),
			)
		})
		.collect()
}

/// Wrap every extension-lane test package as an `Instance<TestPackageSchema>`.
pub fn TestExtensionPackage_Instances() -> Vec<Instance<TestPackageSchema>> {
	crate::Test::Stage::Runtime::Extension_Packages
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TestExtensionPackage@{}", Row.Name),

				*Row,

				Policy_Of("TestExtensionPackage", "Test"),

				Provenance_Of("Rest.Test.Stage.Runtime"),
			)
		})
		.collect()
}

/// One upstream extension test compile root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestCompileSchema;

impl Kind for TestCompileSchema {
	type Row = crate::Test::Build::Extension::Compile;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestCompileSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestCompile";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Extension", "Source", "Output", "Escape", "Skip"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.ID.trim().is_empty()
			|| Row.Extension.trim().is_empty()
			|| Row.Source.trim().is_empty()
			|| Row.Output.trim().is_empty()
		{
			Err(String::from(
				"test compile row needs id, extension, source and output",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every upstream extension test compile root as an `Instance<TestCompileSchema>`.
pub fn TestCompile_Instances() -> Vec<Instance<TestCompileSchema>> {
	crate::Test::Build::Extension::Compiles
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TestCompile@{}", Row.ID),

				*Row,

				Policy_Of("TestCompile", "Test"),

				Provenance_Of("Rest.Test.Build.Extension"),
			)
		})
		.collect()
}

/// One upstream extension-host test suite invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestSuiteSchema;

impl Kind for TestSuiteSchema {
	type Row = crate::Test::Build::Extension::Suite;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestSuiteSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestSuite";

	fn Columns() -> &'static [&'static str] {
		&[
			"ID",
			"Extension",
			"Compile",
			"TestPrefix",
			"DevelopmentPath",
			"TestsPath",
			"Workspace",
		]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.ID.trim().is_empty()
			|| Row.Extension.trim().is_empty()
			|| Row.Compile.trim().is_empty()
			|| Row.Tests_Path.trim().is_empty()
		{
			Err(String::from(
				"test suite row needs id, extension, compile and tests path",
			))
		} else {
			Ok(())
		}
	}
}

/// Wrap every upstream extension-host test suite as an `Instance<TestSuiteSchema>`.
pub fn TestSuite_Instances() -> Vec<Instance<TestSuiteSchema>> {
	crate::Test::Build::Extension::Suites
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TestSuite@{}", Row.ID),

				*Row,

				Policy_Of("TestSuite", "Test"),

				Provenance_Of("Rest.Test.Build.Extension"),
			)
		})
		.collect()
}

/// One verbatim extension fixture copied from `<Dependency>` to `<Target>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestCarrySchema;

impl Kind for TestCarrySchema {
	type Row = crate::Test::Build::Extension::Carry;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestCarrySchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestCarry";

	fn Columns() -> &'static [&'static str] { &["Source", "Directory"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Source.trim().is_empty() {
			Err(String::from("test carry row needs a source path"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every verbatim extension fixture as an `Instance<TestCarrySchema>`.
pub fn TestCarry_Instances() -> Vec<Instance<TestCarrySchema>> {
	crate::Test::Build::Extension::Carries
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("TestCarry@{}", Row.Source),

				*Row,

				Policy_Of("TestCarry", "Test"),

				Provenance_Of("Rest.Test.Build.Extension"),
			)
		})
		.collect()
}

/// One upstream extension test runner closure file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestRunnerSchema;

impl Kind for TestRunnerSchema {
	type Row = &'static str;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for TestRunnerSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestTestRunner";

	fn Columns() -> &'static [&'static str] { &["Path"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("test runner row needs a path"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every upstream extension test runner closure file as an `Instance<TestRunnerSchema>`.
pub fn TestRunner_Instances() -> Vec<Instance<TestRunnerSchema>> {
	crate::Test::Build::Extension::Runner
		.iter()
		.map(|File| {
			Instance::With_Policy(
				format!("TestRunner@{File}"),

				*File,

				Policy_Of("TestRunner", "Test"),

				Provenance_Of("Rest.Test.Build.Extension"),
			)
		})
		.collect()
}

/// One exclusion family transcribed from upstream's ESBuild/Exclude tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExcludeFamilySchema;

impl Kind for ExcludeFamilySchema {
	type Row = crate::Exclude::Exclusion::Struct;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for ExcludeFamilySchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestExcludeFamily";

	fn Columns() -> &'static [&'static str] {
		&["Identity", "Kind", "Patterns"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Identity.trim().is_empty() || Row.Patterns.is_empty() {
			Err(String::from("exclusion family needs an identity and patterns"))
		} else if Row.Patterns.iter().any(|Pattern| Pattern.trim().is_empty()) {
			Err(String::from("exclusion family pattern must not be empty"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every declared exclusion family as an `Instance<ExcludeFamilySchema>`.
pub fn ExcludeFamily_Instances() -> Vec<Instance<ExcludeFamilySchema>> {
	crate::Exclude::Family::Fn()
		.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("ExcludeFamily@{}", Row.Identity),

				Row,

				Policy_Of("Exclude", "All"),

				Provenance_Of("Rest.Exclude.Family"),
			)
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use Common::Surface::Schema::Knowledge;

	#[test]
	fn Policy_Tables_Project_To_Valid_Catalogs() {
		assert_eq!(
			super::BuiltInOmission_Instances().len(),
			crate::Exclude::BuiltIn::Entries.len()
		);

		assert!(Knowledge::<super::BuiltInOmissionSchema>::From(super::BuiltInOmission_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ModulePruneSchema>::From(super::ModulePrune_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ModulePlatformSchema>::From(super::ModulePlatform_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ReachTopicSchema>::From(super::ReachTopic_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::LeanDeltaSchema>::From(super::LeanDelta_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::TelemetryHostSchema>::From(super::TelemetryHost_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::TelemetrySubpathSchema>::From(super::TelemetrySubpath_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ServiceWorkerEditSchema>::From(super::ServiceWorkerEdit_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ExtensionEntrySourceSchema>::From(super::ExtensionEntrySource_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ProductReplacementSchema>::From(super::ProductReplacement_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ServerServiceSchema>::From(super::ServerService_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::ServerExcludeSchema>::From(super::ServerExclude_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestHarnessFile_Instances().len(),
			crate::Test::Stage::Harness::Files.len()
		);

		assert_eq!(
			super::ExcludeFamily_Instances().len(),
			crate::Exclude::Family::Fn().len()
		);

		assert!(Knowledge::<super::ExcludeFamilySchema>::From(super::ExcludeFamily_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::TestHarnessFileSchema>::From(super::TestHarnessFile_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestFixture_Instances().len(),
			crate::Test::Stage::Runtime::Fixtures.len()
		);

		assert!(Knowledge::<super::TestFixtureSchema>::From(super::TestFixture_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestPackage_Instances().len(),
			crate::Test::Stage::Runtime::Packages.len()
		);

		assert!(Knowledge::<super::TestPackageSchema>::From(super::TestPackage_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestExtensionPackage_Instances().len(),
			crate::Test::Stage::Runtime::Extension_Packages.len()
		);

		assert!(Knowledge::<super::TestPackageSchema>::From(super::TestExtensionPackage_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestCompile_Instances().len(),
			crate::Test::Build::Extension::Compiles.len()
		);

		assert!(Knowledge::<super::TestCompileSchema>::From(super::TestCompile_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestSuite_Instances().len(),
			crate::Test::Build::Extension::Suites.len()
		);

		assert!(Knowledge::<super::TestSuiteSchema>::From(super::TestSuite_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestCarry_Instances().len(),
			crate::Test::Build::Extension::Carries.len()
		);

		assert!(Knowledge::<super::TestCarrySchema>::From(super::TestCarry_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(
			super::TestRunner_Instances().len(),
			crate::Test::Build::Extension::Runner.len()
		);

		assert!(Knowledge::<super::TestRunnerSchema>::From(super::TestRunner_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::PayloadDisabledSchema>::From(super::PayloadDisabled_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert!(Knowledge::<super::RewriteOwnedModuleSchema>::From(super::RewriteOwnedModule_Instances(), "1", "All", "Rest.Policy", "Default").Validate().is_ok());

		assert_eq!(super::RewriteOwnedModule_Of("Icon").len(), 2);

		assert_eq!(super::RewriteOwnedModule_Of("Worker").len(), 7);
	}

	#[test]
	fn Invalid_Policy_Rows_Are_Rejected() {
		use Common::Surface::Schema::Schema as _;

		assert!(
			super::BuiltInOmissionSchema::Validate(&crate::Exclude::BuiltIn::Entry {
				Directory:"",

				Decision:crate::Exclude::BuiltIn::Decision::Proprietary,

				Capability:"chat",

				Reason:"test",
			})
			.is_err()
		);

		assert!(super::ModulePruneSchema::Validate(&("", "reason")).is_err());

		assert!(super::LeanDeltaSchema::Validate(&("Feature", &[])).is_err());

		assert!(super::TelemetryHostSchema::Validate(&("same", "same")).is_err());

		assert!(
			super::ProductReplacementSchema::Validate(&("same", "same".to_string()))
				.is_err()
		);

		assert!(super::PayloadDisabledSchema::Validate(&("PartZIndex", "")).is_err());

		assert!(
			super::RewriteOwnedModuleSchema::Validate(&("Worker", "../escape.js"))
				.is_err()
		);

		assert!(
			super::ExcludeFamilySchema::Validate(&crate::Exclude::Exclusion::Struct {
				Identity:"Electron",
				Kind:crate::Exclude::Kind::Enum::Path,
				Patterns:&[],
			})
			.is_err()
		);

		assert!(super::TestHarnessFileSchema::Validate(&"").is_err());

		assert!(super::TestRunnerSchema::Validate(&"").is_err());

		assert!(
			super::TestFixtureSchema::Validate(&crate::Test::Stage::Runtime::Fixture {
				Directory:false,
				Path:"",
			})
			.is_err()
		);

		assert!(
			super::TestPackageSchema::Validate(&crate::Test::Stage::Runtime::Package {
				Allow_Drift:false,
				Modules:&[],
				Name:"mocha",
				Requested:"^10.8.2",
			})
			.is_err()
		);

		assert!(
			super::TestCompileSchema::Validate(&crate::Test::Build::Extension::Compile {
				Escape:&[],
				Extension:"git",
				ID:"",
				Output:"out",
				Skip:&[],
				Source:"src",
			})
			.is_err()
		);

		assert!(
			super::TestSuiteSchema::Validate(&crate::Test::Build::Extension::Suite {
				Compile:"git",
				Development_Path:"extensions/git",
				Extension:"git",
				ID:"git",
				Test_Prefix:"",
				Tests_Path:"",
				Workspace:None,
			})
			.is_err()
		);

		assert!(
			super::TestCarrySchema::Validate(&crate::Test::Build::Extension::Carry {
				Directory:false,
				Source:"",
			})
			.is_err()
		);
	}

	#[test]
	fn Product_Replacements_Use_Generated_Product_Identity() {
		let Pairs = crate::Rewrite::Shapes::Product::Replacements::Pairs();

		assert_eq!(
			Pairs
				.iter()
				.find(|(From, _)| *From == "code-oss")
				.map(|(_, To)| To.as_str()),
			Some(Common::Generated::ProductIdentity::ProductApplicationName)
		);
	}
}
