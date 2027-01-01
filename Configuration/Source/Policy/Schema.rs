//! # Policy::Schema: Rest-authored product, packaging and rewrite policy tables as Container rows
//!
//! ## Contract
//!
//! - Every Rest-authored policy table (built-in omission decisions, module
//!   prune patterns, prebuilt platform names, reach topics, lean deltas,
//!   telemetry host/subpath rewrites, webview service-worker edits, extension
//!   entry overrides, product identity replacements, server service tokens,
//!   server gate exclusions and the authored Test harness
//!   fixture/compile/suite/package tables) is a `Common::Notice::Kind` subject
//!   whose `Body` is the existing table row (no parallel row type or table).
//! - `*_Containers()` wrap the existing rows as typed
//!   `Common::Notice::Container<Subject>` rows with a typed `RuleFields` rule
//!   (`Guard = "Policy"`, `Scope = "Global"`) and `OriginFields` provenance
//!   naming the owning Rest module; rows validate through the Kind hook.
//! - Authored product/packaging policy owners stay authoritative: this module
//!   projects them, never duplicates or removes them. `Exclude::BuiltIn`,
//!   `Modules::Prune`, `Reach::Explore::Classify::Topics`,
//!   `Server::Gate::Lean`, `Rewrite::Pass::Telemetry::{Hosts,Subpaths}`,
//!   `Rewrite::Shapes::Webview::Patch::Service_Worker_Edits`,
//!   `Rewrite::Shapes::Product::Replacements`,
//!   `Extension::Browser::ENTRY_SOURCES`, `Modules::Platforms`,
//!   `Server::Product::Services` and `Server::Gate::Exclude` remain the one
//!   authored table each; disabled payloads (`PayloadDisabledKind`) and
//!   rewrite-owned module paths (`RewriteOwnedModuleKind`) are projected here
//!   so `Payload_Table` and `Owned_Modules` read typed rows instead of raw hand
//!   const lists.
//! - `MUST NOT` read files, author rows or duplicate a Store family; consumers
//!   pass the rows they already read from the owning Rest modules.
//!
//! ## Limits
//!
//! - In-memory typed projection only; redb rows and generated projections stay
//!   with `Store::Derived`/`Maintain` codegen.
//! - Product identity replacement right-hand sides are derived from the
//!   generated `Common::Generated::ProductIdentity` projection, not authored
//!   here.

/// The typed shipping decision for each omitted upstream built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuiltInOmissionKind;

impl Kind for BuiltInOmissionKind {
	type Body = crate::Exclude::BuiltIn::Entry;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestBuiltInOmission";

	fn Columns() -> &'static [&'static str] {
		&["Directory", "Decision", "Capability", "Reason"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every built-in omission decision as an `Container<BuiltInOmissionKind>`.
crate::Define_Rest_Projection!(pub BuiltInOmission_Containers, BuiltInOmissionKind, wrap crate::Exclude::BuiltIn::Entries.iter(), |Entry: &crate::Exclude::BuiltIn::Entry| format!("BuiltInOmission@{}", Entry.Directory), |Entry| *Entry, |Entry| Common::NoticeSupport::Rule_Of(Entry.Capability, "All"), |Entry| Common::NoticeSupport::Origin_Of("Rest.Exclude.BuiltIn"));

/// The path patterns a placed package never needs at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModulePruneKind;

impl Kind for ModulePruneKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestModulePrune";

	fn Columns() -> &'static [&'static str] { &["Pattern", "Reason"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from("module prune row needs a pattern and reason"))
		} else {
			Ok(())
		}
	}
}

// Wrap every module prune pattern as an `Container<ModulePruneKind>`.
crate::Define_Rest_Projection!(pub ModulePrune_Containers, ModulePruneKind, ModulePrunePreset, crate::Modules::Prune::Const
		.iter(), |Row: &(&str, &str)| format!("ModulePrune@{}", Row.0), |Row| *Row);

/// Platform directory names a prebuilt package can ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModulePlatformKind;

impl Kind for ModulePlatformKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestModulePlatform";

	fn Columns() -> &'static [&'static str] { &["Platform"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("module platform row needs a platform name"))
		} else {
			Ok(())
		}
	}
}

// Wrap every prebuilt platform name as an `Container<ModulePlatformKind>`.
crate::Define_Rest_Projection!(pub ModulePlatform_Containers, ModulePlatformKind, ModulePlatformPreset, crate::Modules::Platforms::Const
		.iter(), |Platform: &&str| format!("ModulePlatform@{}", Platform), |Platform| *Platform);

/// Process topics and their seed module for source-tree exploration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReachTopicKind;

impl Kind for ReachTopicKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestReachTopic";

	fn Columns() -> &'static [&'static str] { &["Topic", "Seed"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from("reach topic row needs a topic and seed module"))
		} else {
			Ok(())
		}
	}
}

// Wrap every reach topic as an `Container<ReachTopicKind>`.
crate::Define_Rest_Projection!(pub ReachTopic_Containers, ReachTopicKind, ReachTopicPreset, crate::Reach::Explore::Classify::Topics::Const
		.iter(), |Row: &(&str, &str)| format!("ReachTopic@{}", Row.0), |Row| *Row);

/// Named lean deltas: optional packages a variant may drop by feature name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LeanDeltaKind;

impl Kind for LeanDeltaKind {
	type Body = (&'static str, &'static [&'static str]);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestLeanDelta";

	fn Columns() -> &'static [&'static str] { &["Feature", "Packages"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every lean delta as an `Container<LeanDeltaKind>`.
crate::Define_Rest_Projection!(pub LeanDelta_Containers, LeanDeltaKind, LeanDeltaPreset, crate::Server::Gate::Lean::Const
		.iter(), |Row: &(&str, &[&str])| format!("LeanDelta@{}", Row.0), |Row| *Row);

/// Endpoint host literals the telemetry rewrite replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TelemetryHostKind;

impl Kind for TelemetryHostKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTelemetryHost";

	fn Columns() -> &'static [&'static str] { &["From", "To"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1
		{
			Err(String::from(
				"telemetry host row needs two distinct non-empty endpoints",
			))
		} else {
			Ok(())
		}
	}
}

// Wrap every telemetry host rewrite as an `Container<TelemetryHostKind>`.
crate::Define_Rest_Projection!(pub TelemetryHost_Containers, TelemetryHostKind, TelemetryHostPreset, crate::Rewrite::Pass::Telemetry::Hosts::Const
		.iter(), |Row: &(&str, &str)| format!("TelemetryHost@{}", Row.0), |Row| *Row);

/// 1DS browser bundle subpaths the telemetry rewrite repairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TelemetrySubpathKind;

impl Kind for TelemetrySubpathKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTelemetrySubpath";

	fn Columns() -> &'static [&'static str] { &["From", "To"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1
		{
			Err(String::from(
				"telemetry subpath row needs two distinct non-empty subpaths",
			))
		} else {
			Ok(())
		}
	}
}

// Wrap every telemetry subpath rewrite as an `Container<TelemetrySubpathKind>`.
crate::Define_Rest_Projection!(pub TelemetrySubpath_Containers, TelemetrySubpathKind, TelemetrySubpathPreset, crate::Rewrite::Pass::Telemetry::Subpaths::Const
		.iter(), |Row: &(&str, &str)| format!("TelemetrySubpath@{}", Row.0), |Row| *Row);

/// Anchored rewrites of the upstream webview service-worker patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServiceWorkerEditKind;

impl Kind for ServiceWorkerEditKind {
	type Body = (&'static str, &'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestServiceWorkerEdit";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Anchor", "Replacement"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every service-worker edit as an `Container<ServiceWorkerEditKind>`.
crate::Define_Rest_Projection!(pub ServiceWorkerEdit_Containers, ServiceWorkerEditKind, ServiceWorkerEditPreset, crate::Rewrite::Shapes::Webview::Patch::Service_Worker_Edits::Const
		.iter(), |Row: &(&str, &str, &str)| format!("ServiceWorkerEdit@{}", Row.0), |Row| *Row);

/// Manifest browser entries whose emitted bundle name differs from the source
/// module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExtensionEntrySourceKind;

impl Kind for ExtensionEntrySourceKind {
	type Body = (&'static str, &'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestExtensionEntrySource";

	fn Columns() -> &'static [&'static str] {
		&["Extension", "ManifestEntry", "SourceModule"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every extension entry-source override as an
// `Container<ExtensionEntrySourceKind>`.
crate::Define_Rest_Projection!(pub ExtensionEntrySource_Containers, ExtensionEntrySourceKind, ExtensionEntrySourcePreset, crate::Extension::Browser::ENTRY_SOURCES
		.iter(), |Row: &(&str, &str, &str)| format!("ExtensionEntrySource@{}", Row.0), |Row| *Row);

/// Product identity replacements derived from
/// `Common::Generated::ProductIdentity`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProductReplacementKind;

impl Kind for ProductReplacementKind {
	type Body = (&'static str, String);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestProductReplacement";

	fn Columns() -> &'static [&'static str] { &["From", "To"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1
		{
			Err(String::from(
				"product replacement row needs two distinct non-empty identities",
			))
		} else {
			Ok(())
		}
	}
}

// Wrap every product identity replacement as an
// `Container<ProductReplacementKind>`.
crate::Define_Rest_Projection_NonCopy!(pub ProductReplacement_Containers, ProductReplacementKind, ProductReplacementPreset, crate::Rewrite::Shapes::Product::Replacements::Pairs()
		.into_iter(), |Row: &(&'static str, String)| format!("ProductReplacement@{}", Row.0), |Row| Row);

/// Server service tokens the whole-tree apply pass may materialise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServerServiceKind;

impl Kind for ServerServiceKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestServerService";

	fn Columns() -> &'static [&'static str] { &["Service"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("server service row needs a service token"))
		} else {
			Ok(())
		}
	}
}

// Wrap every server service token as an `Container<ServerServiceKind>`.
crate::Define_Rest_Projection!(pub ServerService_Containers, ServerServiceKind, ServerServicePreset, crate::Server::Product::Services::Const
		.iter(), |Service: &&str| format!("ServerService@{}", Service), |Service| *Service);

/// Path fragments the server compile skips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServerExcludeKind;

impl Kind for ServerExcludeKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestServerExclude";

	fn Columns() -> &'static [&'static str] { &["Fragment"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("server exclude row needs a path fragment"))
		} else {
			Ok(())
		}
	}
}

// Wrap every server gate exclusion fragment as an
// `Container<ServerExcludeKind>`.
crate::Define_Rest_Projection!(pub ServerExclude_Containers, ServerExcludeKind, ServerExcludePreset, crate::Server::Gate::Exclude::Const
		.iter(), |Fragment: &&str| format!("ServerExclude@{}", Fragment), |Fragment| *Fragment);

/// Payload names temporarily disabled without deleting their definitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PayloadDisabledKind;

impl Kind for PayloadDisabledKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestPayloadDisabled";

	fn Columns() -> &'static [&'static str] { &["Payload", "Reason"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from(
				"disabled payload row needs a payload name and reason",
			))
		} else {
			Ok(())
		}
	}
}

// Wrap every disabled payload as an `Container<PayloadDisabledKind>`.
crate::Define_Rest_Preset!(
	PayloadDisabledPreset,
	"Workbench",
	"All",
	"Rest.Rewrite.Shapes.Payload.Table.Payload_Table"
);

crate::Define_Rest_Projection!(pub PayloadDisabled_Containers, PayloadDisabledKind, PayloadDisabledPreset, [("PartZIndex", "the injected z-index ladder broke workbench layering: HTML .monaco-action-bar menus rendered behind the workbench; remove this row to re-enable the preserved PartZIndex payload")].into_iter(), |Row: (&str, &str)| format!("PayloadDisabled@{}", Row.0), |Row| Row);

/// Names of the payloads temporarily disabled by policy.
pub fn PayloadDisabled_Names() -> Vec<&'static str> {
	PayloadDisabled_Containers().into_iter().map(|Each| Each.Body.0).collect()
}

/// Tree-relative modules the resource rewrites own (live-watch recompile map).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RewriteOwnedModuleKind;

impl Kind for RewriteOwnedModuleKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestRewriteOwnedModule";

	fn Columns() -> &'static [&'static str] { &["Owner", "Module"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			return Err(String::from(
				"rewrite-owned module row needs an owner and module",
			));
		}

		if Row.1.starts_with('/')
			|| Row
				.1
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

// Wrap every rewrite-owned module as an `Container<RewriteOwnedModuleKind>`.
pub fn RewriteOwnedModule_Containers() -> Vec<Container<RewriteOwnedModuleKind>>
{
	let Rows: [(&'static str, &'static str); 9] = [
		("Icon", "vs/platform/theme/browser/iconsStyleSheet.js"),
		("Icon", "vs/workbench/services/themes/browser/fileIconThemeData.js"),
		("Worker", "vs/editor/browser/services/editorWorkerService.js"),
		(
			"Worker",
			"vs/platform/profiling/electron-browser/profileAnalysisWorkerService.js",
		),
		("Worker", "vs/workbench/contrib/mediaPreview/browser/imageViewer.js"),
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
			Wrap(
				format!("RewriteOwnedModule@{}:{}", Row.0, Row.1),
				Row,
				Rule_Of("Rewrite", "All"),
				Origin_Of("Rest.Rewrite.Resource"),
			)
		})
		.collect()
}

/// Tree-relative modules owned by one rewrite family, from the schema rows.
pub fn RewriteOwnedModule_Of(Owner: &str) -> Vec<String> {
	RewriteOwnedModule_Containers()
		.into_iter()
		.filter(|Each| Each.Body.0 == Owner)
		.map(|Each| String::from(Each.Body.1))
		.collect()
}

/// The harness files staged into `<Out>/vs/land-test/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestHarnessFileKind;

#[cfg(feature = "TestStage")]
impl Kind for TestHarnessFileKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestHarnessFile";

	fn Columns() -> &'static [&'static str] { &["File"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("test harness file row needs a file name"))
		} else {
			Ok(())
		}
	}
}

// Wrap every staged harness file as an `Container<TestHarnessFileKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestHarnessFile_Containers, TestHarnessFileKind, TestHarnessFilePreset, crate::Test::Stage::Harness::Files
		.iter(), |File| format!("TestHarnessFile@{File}"), |File| *File);

/// One curated read-only upstream source fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestFixtureKind;

#[cfg(feature = "TestStage")]
impl Kind for TestFixtureKind {
	type Body = crate::Test::Stage::Runtime::Fixture;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestFixture";

	fn Columns() -> &'static [&'static str] { &["Path", "Directory"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Path.trim().is_empty() {
			Err(String::from("test fixture row needs a path"))
		} else {
			Ok(())
		}
	}
}

// Wrap every curated source fixture as an `Container<TestFixtureKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestFixture_Containers, TestFixtureKind, TestFixturePreset, crate::Test::Stage::Runtime::Fixtures
		.iter(), |Row| format!("TestFixture@{}", Row.Path), |Row| *Row);

/// One upstream test-only package and the modules that need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestPackageKind;

#[cfg(feature = "TestStage")]
impl Kind for TestPackageKind {
	type Body = crate::Test::Stage::Runtime::Package;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestPackage";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Requested", "Modules", "AllowDrift"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every Node-lane test package as an `Container<TestPackageKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestPackage_Containers, TestPackageKind, TestPackagePreset, crate::Test::Stage::Runtime::Packages
		.iter(), |Row| format!("TestPackage@{}", Row.Name), |Row| *Row);

// Wrap every extension-lane test package as an `Container<TestPackageKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestExtensionPackage_Containers, TestPackageKind, TestExtensionPackagePreset, crate::Test::Stage::Runtime::Extension_Packages
		.iter(), |Row| format!("TestExtensionPackage@{}", Row.Name), |Row| *Row);

/// One upstream extension test compile root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestCompileKind;

#[cfg(feature = "TestStage")]
impl Kind for TestCompileKind {
	type Body = crate::Test::Build::Extension::Compile;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestCompile";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Extension", "Source", "Output", "Escape", "Skip"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every upstream extension test compile root as an
// `Container<TestCompileKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestCompile_Containers, TestCompileKind, TestCompilePreset, crate::Test::Build::Extension::Compiles
		.iter(), |Row| format!("TestCompile@{}", Row.ID), |Row| *Row);

/// One upstream extension-host test suite invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestSuiteKind;

#[cfg(feature = "TestStage")]
impl Kind for TestSuiteKind {
	type Body = crate::Test::Build::Extension::Suite;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestSuite";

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

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

// Wrap every upstream extension-host test suite as an
// `Container<TestSuiteKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestSuite_Containers, TestSuiteKind, TestSuitePreset, crate::Test::Build::Extension::Suites
		.iter(), |Row| format!("TestSuite@{}", Row.ID), |Row| *Row);

/// One verbatim extension fixture copied from `<Dependency>` to `<Target>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestCarryKind;

#[cfg(feature = "TestStage")]
impl Kind for TestCarryKind {
	type Body = crate::Test::Build::Extension::Carry;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestCarry";

	fn Columns() -> &'static [&'static str] { &["Source", "Directory"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Source.trim().is_empty() {
			Err(String::from("test carry row needs a source path"))
		} else {
			Ok(())
		}
	}
}

// Wrap every verbatim extension fixture as an `Container<TestCarryKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestCarry_Containers, TestCarryKind, TestCarryPreset, crate::Test::Build::Extension::Carries
		.iter(), |Row| format!("TestCarry@{}", Row.Source), |Row| *Row);

/// One upstream extension test runner closure file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct TestRunnerKind;

#[cfg(feature = "TestStage")]
impl Kind for TestRunnerKind {
	type Body = &'static str;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestTestRunner";

	fn Columns() -> &'static [&'static str] { &["Path"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("test runner row needs a path"))
		} else {
			Ok(())
		}
	}
}

// Wrap every upstream extension test runner closure file as an
// `Container<TestRunnerKind>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub TestRunner_Containers, TestRunnerKind, TestRunnerPreset, crate::Test::Build::Extension::Runner
		.iter(), |File| format!("TestRunner@{File}"), |File| *File);

/// One exclusion family transcribed from upstream's ESBuild/Exclude tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExcludeFamilyKind;

impl Kind for ExcludeFamilyKind {
	type Body = crate::Exclude::Exclusion::ExcludeExclusion;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestExcludeFamily";

	fn Columns() -> &'static [&'static str] {
		&["Identity", "Kind", "Patterns"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Identity.trim().is_empty() || Row.Patterns.is_empty() {
			Err(String::from("exclusion family needs an identity and patterns"))
		} else if Row.Patterns.iter().any(|Pattern| Pattern.trim().is_empty()) {
			Err(String::from("exclusion family pattern must not be empty"))
		} else {
			Ok(())
		}
	}
}

// Wrap every declared exclusion family as an `Container<ExcludeFamilyKind>`.
crate::Define_Rest_Projection!(pub ExcludeFamily_Containers, ExcludeFamilyKind, ExcludeFamilyPreset, crate::Exclude::Family::Fn()
		.into_iter(), |Row: crate::Exclude::Exclusion::ExcludeExclusion| format!("ExcludeFamily@{}", Row.Identity), |Row| Row);

crate::Define_Rest_Preset!(
	ModulePrunePreset,
	"Packaging",
	"All",
	"Rest.Modules.Prune"
);

crate::Define_Rest_Preset!(
	ModulePlatformPreset,
	"Packaging",
	"All",
	"Rest.Modules.Platforms"
);

crate::Define_Rest_Preset!(
	ReachTopicPreset,
	"Research",
	"All",
	"Rest.Reach.Explore.Classify.Topics"
);

crate::Define_Rest_Preset!(
	LeanDeltaPreset,
	"Packaging",
	"All",
	"Rest.Server.Gate.Lean"
);

crate::Define_Rest_Preset!(
	TelemetryHostPreset,
	"Telemetry",
	"All",
	"Rest.Rewrite.Pass.Telemetry.Hosts"
);

crate::Define_Rest_Preset!(
	TelemetrySubpathPreset,
	"Telemetry",
	"All",
	"Rest.Rewrite.Pass.Telemetry.Subpaths"
);

crate::Define_Rest_Preset!(
	ServiceWorkerEditPreset,
	"Webview",
	"All",
	"Rest.Rewrite.Shapes.Webview.Patch.Service_Worker_Edits"
);

crate::Define_Rest_Preset!(
	ExtensionEntrySourcePreset,
	"Extension",
	"All",
	"Rest.Extension.Browser.ENTRY_SOURCES"
);

crate::Define_Rest_Preset!(
	ProductReplacementPreset,
	"Product",
	"All",
	"Rest.Rewrite.Shapes.Product.Replacements"
);

crate::Define_Rest_Preset!(
	ServerServicePreset,
	"Server",
	"All",
	"Rest.Server.Product.Services"
);

crate::Define_Rest_Preset!(
	ServerExcludePreset,
	"Server",
	"All",
	"Rest.Server.Gate.Exclude"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestHarnessFilePreset,
	"TestHarness",
	"Test",
	"Rest.Test.Stage.Harness"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestFixturePreset,
	"TestFixture",
	"Test",
	"Rest.Test.Stage.Runtime"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestPackagePreset,
	"TestPackage",
	"Test",
	"Rest.Test.Stage.Runtime"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestExtensionPackagePreset,
	"TestExtensionPackage",
	"Test",
	"Rest.Test.Stage.Runtime"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestCompilePreset,
	"TestCompile",
	"Test",
	"Rest.Test.Build.Extension"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestSuitePreset,
	"TestSuite",
	"Test",
	"Rest.Test.Build.Extension"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestCarryPreset,
	"TestCarry",
	"Test",
	"Rest.Test.Build.Extension"
);

#[cfg(feature = "TestStage")]
crate::Define_Rest_Preset!(
	TestRunnerPreset,
	"TestRunner",
	"Test",
	"Rest.Test.Build.Extension"
);

crate::Define_Rest_Preset!(
	ExcludeFamilyPreset,
	"Exclude",
	"All",
	"Rest.Exclude.Family"
);

#[cfg(test)]
mod Tests {
	use Common::Notice::{ContainerRow as _, Kind as _};

	fn Assert_Valid<Subject: Common::Notice::ContainerRow>(
		Rows: Vec<Common::Notice::Container<Subject>>,
	) {
		assert!(!Subject::Row_Is_Empty(&Rows), "{}", Subject::Name);

		assert!(Subject::Row_Count(&Rows).As_U64() > 0, "{}", Subject::Name);

		for Row in Rows {
			assert!(Subject::Validate(&Row.Body).is_ok(), "{}", Row.NoticeID);
		}
	}

	#[test]
	fn Policy_Tables_Project_To_Valid_Containers() {
		Assert_Valid(super::BuiltInOmission_Containers());

		Assert_Valid(super::ModulePrune_Containers());

		Assert_Valid(super::ModulePlatform_Containers());

		Assert_Valid(super::ReachTopic_Containers());

		Assert_Valid(super::LeanDelta_Containers());

		Assert_Valid(super::TelemetryHost_Containers());

		Assert_Valid(super::TelemetrySubpath_Containers());

		Assert_Valid(super::ServiceWorkerEdit_Containers());

		Assert_Valid(super::ExtensionEntrySource_Containers());

		Assert_Valid(super::ProductReplacement_Containers());

		Assert_Valid(super::ServerService_Containers());

		Assert_Valid(super::ServerExclude_Containers());

		Assert_Valid(super::ExcludeFamily_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestHarnessFile_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestFixture_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestPackage_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestExtensionPackage_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestCompile_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestSuite_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestCarry_Containers());

		#[cfg(feature = "TestStage")]
		Assert_Valid(super::TestRunner_Containers());

		Assert_Valid(super::PayloadDisabled_Containers());

		Assert_Valid(super::RewriteOwnedModule_Containers());

		assert!(super::RewriteOwnedModule_Of("Unknown").is_empty());

		assert!(!super::RewriteOwnedModule_Of("Worker").is_empty());
	}

	#[test]
	fn Invalid_Policy_Rows_Are_Rejected() {
		use Common::Notice::Kind as _;

		assert!(
			super::BuiltInOmissionKind::Validate(
				&crate::Exclude::BuiltIn::Entry {
					Directory: "",

					Decision: crate::Exclude::BuiltIn::Decision::Proprietary,

					Capability: "chat",

					Reason: "test",
				}
			)
			.is_err()
		);

		assert!(super::ModulePruneKind::Validate(&("", "reason")).is_err());

		assert!(super::LeanDeltaKind::Validate(&("Feature", &[])).is_err());

		assert!(super::TelemetryHostKind::Validate(&("same", "same")).is_err());

		assert!(
			super::ProductReplacementKind::Validate(&(
				"same",
				"same".to_string()
			))
			.is_err()
		);

		assert!(
			super::PayloadDisabledKind::Validate(&("PartZIndex", "")).is_err()
		);

		assert!(
			super::RewriteOwnedModuleKind::Validate(&(
				"Worker",
				"../escape.js"
			))
			.is_err()
		);

		assert!(
			super::ExcludeFamilyKind::Validate(
				&crate::Exclude::Exclusion::ExcludeExclusion {
					Identity: "Electron",
					Kind: crate::Exclude::Kind::ExcludeKindEnum::Path,
					Patterns: &[],
				}
			)
			.is_err()
		);

		assert!(super::TestHarnessFileKind::Validate(&"").is_err());

		assert!(super::TestRunnerKind::Validate(&"").is_err());

		assert!(
			super::TestFixtureKind::Validate(
				&crate::Test::Stage::Runtime::Fixture {
					Directory: false,
					Path: "",
				}
			)
			.is_err()
		);

		assert!(
			super::TestPackageKind::Validate(
				&crate::Test::Stage::Runtime::Package {
					Allow_Drift: false,
					Modules: &[],
					Name: "mocha",
					Requested: "^10.8.2",
				}
			)
			.is_err()
		);

		assert!(
			super::TestCompileKind::Validate(
				&crate::Test::Build::Extension::Compile {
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

		assert!(
			super::TestSuiteKind::Validate(
				&crate::Test::Build::Extension::Suite {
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

		assert!(
			super::TestCarryKind::Validate(
				&crate::Test::Build::Extension::Carry {
					Directory: false,
					Source: "",
				}
			)
			.is_err()
		);
	}

	crate::Define_Rest_Law_Test!(
		Law_Policy_BuiltInOmission,
		super::BuiltInOmission_Containers,
		super::BuiltInOmissionKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ModulePrune,
		super::ModulePrune_Containers,
		super::ModulePruneKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ModulePlatform,
		super::ModulePlatform_Containers,
		super::ModulePlatformKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ReachTopic,
		super::ReachTopic_Containers,
		super::ReachTopicKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_LeanDelta,
		super::LeanDelta_Containers,
		super::LeanDeltaKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_TelemetryHost,
		super::TelemetryHost_Containers,
		super::TelemetryHostKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_TelemetrySubpath,
		super::TelemetrySubpath_Containers,
		super::TelemetrySubpathKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ServiceWorkerEdit,
		super::ServiceWorkerEdit_Containers,
		super::ServiceWorkerEditKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ExtensionEntrySource,
		super::ExtensionEntrySource_Containers,
		super::ExtensionEntrySourceKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ProductReplacement,
		super::ProductReplacement_Containers,
		super::ProductReplacementKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ServerService,
		super::ServerService_Containers,
		super::ServerServiceKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ServerExclude,
		super::ServerExclude_Containers,
		super::ServerExcludeKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_PayloadDisabled,
		super::PayloadDisabled_Containers,
		super::PayloadDisabledKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_RewriteOwnedModule,
		super::RewriteOwnedModule_Containers,
		super::RewriteOwnedModuleKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestHarnessFile,
		super::TestHarnessFile_Containers,
		super::TestHarnessFileKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestFixture,
		super::TestFixture_Containers,
		super::TestFixtureKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestPackage,
		super::TestPackage_Containers,
		super::TestPackageKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestExtensionPackage,
		super::TestExtensionPackage_Containers,
		super::TestPackageKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestCompile,
		super::TestCompile_Containers,
		super::TestCompileKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestSuite,
		super::TestSuite_Containers,
		super::TestSuiteKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestCarry,
		super::TestCarry_Containers,
		super::TestCarryKind
	);

	#[cfg(feature = "TestStage")]
	crate::Define_Rest_Law_Test!(
		Law_Policy_TestRunner,
		super::TestRunner_Containers,
		super::TestRunnerKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Policy_ExcludeFamily,
		super::ExcludeFamily_Containers,
		super::ExcludeFamilyKind
	);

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

use Common::{
	Notice::{
		AbilityFields,
		Channel,
		Container,
		ContainerMeasure,
		ContextFields,
		Kind,
		LayoutFields,
		LinkFields,
		NoFacets,
		NoticeStatus,
		OriginFields,
		RuleFields,
		ShapeFields,
		StoreFields,
		ViewFields,
		WireFields,
	},
	NoticeSupport::{Origin_Of, Rule_Of, Wrap},
};
