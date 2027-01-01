//! # CLI::Run::Inspect::Fact::SidePassCache: semantic per-derivation side-pass cache
//!
//! ## Contract
//!
//! - `Kind`: the closed set of Rest Fact side-pass derivations (RouteShell,
//!   LifecyclePhase, EffectClaims, TauriConfig, Contribution, ExtensionCatalog,
//!   Require, VSCodeSchema, VSCodeProcessModel, FeatureArea). Each kind owns
//!   its semantic input digest (exact upstream files/trees it reads, missing
//!   inputs contribute a `missing` marker), output family list (Store family
//!   tables it publishes), optional generated file outputs (VSCodeSchema),
//!   semantic generator version and configuration digest (schema, kind version
//!   and output family schemas).
//! - `Probe(Manager, Root, Kind, Input_Digest, Snapshot) -> Decision`: probes
//!   the shared `Hosted::Stage::Cache` slot for the kind. A hit requires the
//!   recorded virtual output row (`fact:Rest.Fact.SidePass.<Name>#Output`) to
//!   match the current canonical digests of the kind's output families and
//!   generated files computed from one `Store::Foundation::Family::Snapshot`.
//!   ExtensionCatalog also verifies its cached contribution surfaces object
//!   (`Target/Knowledge.redb#Rest.Fact.SidePass.extensionCatalog.Surfaces`,
//!   postcard-encoded `Vec<Store::Inventory::Surface::Type>`), so a missing or
//!   corrupt object is a miss. A marker whose `Stage` is not `Stage`
//!   (`Rest.Fact.SidePass`) is rejected as a miss even when the slot and
//!   identity fields match, and prune evicts it. A stale input, changed/missing
//!   output, corrupt marker or disabled cache misses with the shared
//!   `Why_Rebuilt` reason.
//! - `Record(Manager, Root, Kind, Input_Digest, Snapshot, Catalog_Surfaces)`
//!   records the current output rows for a successfully published kind through
//!   `Hosted::Stage::Cache::Record`/`Record_With`; ExtensionCatalog stores its
//!   surfaces as a content-addressed section object so collection references
//!   it. Recording is best effort and never fails the publish.
//! - `Cached_Surfaces(Manager, Outputs)` decodes the ExtensionCatalog surfaces
//!   object from a hit marker for the post-batch surface merge.
//! - `Prune(Manager, Root, Inputs, Snapshot)`: bounded GC through the shared
//!   `Hosted::Stage::Cache::Collect_With_Dead` collection. It evicts side-pass
//!   markers in the `rest-fact-side-pass` namespace that are corrupt, belong to
//!   a removed kind, carry a stale generator/configuration/input identity or an
//!   envelope key that disagrees with its payload, or whose recorded output
//!   families/files/cached surfaces object are no longer current; unreferenced
//!   cached surface objects and temp files are swept by the shared collection
//!   under the manager's limits. A valid kind absent from `Inputs` is kept so a
//!   partial input set cannot wipe unrelated kinds; unrelated stage-cache
//!   namespaces are never evicted by the predicate.
//! - `Invalidate(Manager)` / `Invalidate_Kind(Manager, Kind)`: explicit
//!   invalidation hooks for store shard migration/compaction or owner/schema
//!   changes; they evict matching side-pass markers and run the same bounded
//!   collection so cached surface objects are swept. Shard manifest schema
//!   changes and output row changes also invalidate automatically through
//!   `Configuration_Digest` and `Outputs_Current`.
//! - `Summary` and `Shared()`: typed process-local latest-publish counters
//!   (`Hits`, `Misses`, `Derived`, `Published`, `Pruned`) with a tab-free
//!   `Line()` diagnostic; `Record_Stage_Hit()` records the zero summary for a
//!   whole-stage Fact cache hit where no side-pass probe ran. Probe/record
//!   decision and write counters (`Hit`, `Miss`, `Skip`, `Repair`, `Write`,
//!   `Observe_Corrupt`) and collection prune totals (`Pruned`, with corrupt
//!   removals recorded through `Observe_Corrupt_Removed`) are recorded by the
//!   shared `Hosted::Stage::Cache` owner itself (single producer), so
//!   `Maintain::Performance::Metrics` reports the shared cache counters without
//!   double counting. Corruption heals through `Probe` -> `Record` (corrupt
//!   markers are overwritten, corrupt/missing objects are replaced) and
//!   corrupt/removed entries are evicted by `Prune`.
//!
//! ## Limits
//!
//! - The marker is advisory: a missing/corrupt cache or output always misses
//!   and re-derives; output digests verify current store tables and files, so
//!   tampering or removing rows/files forces recomputation.
//! - Input digests use `Hosted::Digest::Tree` (metadata-validated scanner);
//!   Contribution/ExtensionCatalog include the Editor extensions manifests and
//!   (Contribution) the Editor `src` tree, so unrelated Editor `src` changes
//!   over-invalidate Contribution rather than risking stale rows.
//! - Generator `Version` constants are bumped when a derivation or cached
//!   payload codec changes; schema changes also alter `Configuration_Digest`.
//! - A whole-stage Fact cache hit returns before any side-pass probe or prune;
//!   `Record_Stage_Hit()` records the zero summary so the process-local
//!   Performance snapshot never retains a stale earlier side-pass run.

/// Schema tag of one side-pass cache identity.
pub const Schema: &str = "land.fact-side-pass-cache/1";

/// Shared stage-cache namespace of side-pass derivations.
pub const Namespace: &str = "rest-fact-side-pass";

/// Stage identifier recorded in every side-pass stage-cache marker.
pub const Stage: &str = "Rest.Fact.SidePass";

/// Cache section selector of the ExtensionCatalog contribution surfaces.
pub const Catalog_Surfaces_At: &str =
	"Target/Knowledge.redb#Rest.Fact.SidePass.extensionCatalog.Surfaces";

/// Relative path of the generated Mountain API projection.
pub const VSCode_API_Output: &str =
	"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs";

/// Relative path of the generated Mountain d.ts projection.
pub const VSCode_Dts_Output: &str =
	"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs";

/// One Rest Fact side-pass derivation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
	RouteShell,

	LifecyclePhase,

	EffectClaims,

	TauriConfig,

	Contribution,

	ExtensionCatalog,

	Require,

	VSCodeSchema,

	VSCodeProcessModel,

	FeatureArea,
}

impl Kind {
	/// Every side-pass kind in stable publish order.
	pub fn All() -> [Kind; 10] {
		[
			Kind::RouteShell,
			Kind::LifecyclePhase,
			Kind::EffectClaims,
			Kind::TauriConfig,
			Kind::Contribution,
			Kind::ExtensionCatalog,
			Kind::Require,
			Kind::VSCodeSchema,
			Kind::VSCodeProcessModel,
			Kind::FeatureArea,
		]
	}

	/// The canonical cache slot and diagnostic name.
	pub fn Name(&self) -> &'static str {
		match self {
			Kind::RouteShell => "routeShell",

			Kind::LifecyclePhase => "lifecyclePhase",

			Kind::EffectClaims => "effectClaims",

			Kind::TauriConfig => "tauriConfig",

			Kind::Contribution => "contribution",

			Kind::ExtensionCatalog => "extensionCatalog",

			Kind::Require => "require",

			Kind::VSCodeSchema => "vscodeSchema",

			Kind::VSCodeProcessModel => "vscodeProcessModel",

			Kind::FeatureArea => "featureArea",
		}
	}

	/// Semantic generator version; bump when the derivation or cached payload
	/// codec changes.
	pub fn Version(&self) -> &'static str {
		match self {
			Kind::RouteShell => "1",

			Kind::LifecyclePhase => "1",

			Kind::EffectClaims => "2",

			Kind::TauriConfig => "1",

			Kind::Contribution => "1",

			Kind::ExtensionCatalog => "1",

			Kind::Require => "1",

			Kind::VSCodeSchema => "1",

			Kind::VSCodeProcessModel => "1",

			Kind::FeatureArea => "1",
		}
	}

	/// Store families the derivation publishes.
	pub fn Output_Families(&self) -> &'static [&'static str] {
		match self {
			Kind::RouteShell => &["RouteShell"],

			Kind::LifecyclePhase => &["LifecyclePhase"],

			Kind::EffectClaims => &["EffectClaim"],

			Kind::TauriConfig => &["TauriConfig"],

			Kind::Contribution => {
				&[
					"ContributionMeta",
					"ContributionExtension",
					"ContributionLanguage",
					"ContributionConfigurationKey",
					"ContributionView",
					"ContributionViewContainer",
					"ContributionContextKey",
					"ContributionAPIProposal",
					"ContributionWorkbenchModule",
				]
			},

			Kind::ExtensionCatalog => &["Extension"],

			Kind::Require => &["Require"],

			Kind::VSCodeSchema => {
				&[
					"VSCodeProtocolChannel",
					"VSCodeProtocolShape",
					"VSCodeProtocolMethod",
					"VSCodeProtocolAlias",
					"VSCodeProtocolProxyOrder",
					"VSCodeProtocolProxy",
					"VSCodeProtocolInventory",
					"VSCodeSchemaInterface",
					"VSCodeSchemaMethod",
					"VSCodeSchemaAPI",
					"VSCodeSchemaType",
					"VSCodeSchemaMeta",
					"VSCodeType",
					"VSCodeAPI",
					"VSCodeDTS",
					"VSCodeDTSSurface",
				]
			},

			Kind::VSCodeProcessModel => &["VSCodeProcessModel"],

			Kind::FeatureArea => &["FeatureArea"],
		}
	}

	/// Generated files the derivation writes beside its store rows.
	pub fn Output_Files(&self) -> &'static [&'static str] {
		match self {
			Kind::VSCodeSchema => &[VSCode_API_Output, VSCode_Dts_Output],

			_ => &[],
		}
	}

	/// The virtual output row recorded for this kind.
	pub fn Output_At(&self) -> String {
		format!("fact:{Stage}.{}#Output", self.Name())
	}

	/// Semantic generator identity of this kind.
	pub fn Generator(&self) -> String {
		format!("{Stage}.{}@{}:{Schema}", self.Name(), self.Version())
	}

	/// Semantic configuration digest: schema, kind version, store shard
	/// manifest schema, output family schemas and generated file selectors.
	pub fn Configuration_Digest(&self) -> String {
		let mut Parts: Vec<String> = vec![
			format!("schema={Schema}"),
			format!("kind={}", self.Name()),
			format!("version={}", self.Version()),
			format!("shard_schema={}", Store::Shard::Seal::Schema),
		];

		let Families = Store::Foundation::Family::All::Fn();

		for Family in self.Output_Families() {
			let Family_Schema = Families
				.iter()
				.find(|Each| Each.Name() == *Family)
				.map(|Each| Each.Schema())
				.unwrap_or_else(|| String::from("unknown"));

			Parts.push(format!("family={Family}:{Family_Schema}"));
		}

		for File in self.Output_Files() {
			Parts.push(format!("file={File}"));
		}

		let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

		Hosted::Stage::Digest_Parts(&Refs)
	}

	/// Semantic digest of the exact upstream inputs this derivation reads.
	pub fn Input_Digest(&self, Root: &Path) -> String {
		let Editor = crate::Fact::Upstream::Identity::Resolve_Path(Root);

		let mut Parts: Vec<String> = Vec::new();

		match self {
			Kind::RouteShell => {
				Parts.push(File_Part(
					Root,
					"Element/Common/Configuration/Source/Domain/RouteShell/Table.rs",
				));

				Parts.push(File_Part(
					Root,
					"Element/Common/Configuration/Source/Domain/Route/Routes.rs",
				));
			},

			Kind::LifecyclePhase => {
				Parts.push(Editor_File_Part(
					&Editor,
					"src/vs/workbench/services/lifecycle/common/lifecycle.ts",
				));
			},

			Kind::EffectClaims => {
				return crate::Fact::Upstream::EffectClaimPolicy::Derive::Input_Digest(Root);
			},

			Kind::TauriConfig => {
				Parts.push(File_Part(
					Root,

					Common::Profile::Layout::Manifest::TauriConfiguration::Const,
				));
			},

			Kind::Contribution => {
				Parts.push(Extension_Manifests_Part(&Editor, false));

				Parts.push(Source_Tree_Part(&Editor));
			},

			Kind::ExtensionCatalog => {
				Parts.push(Extension_Manifests_Part(&Editor, true));
			},

			Kind::Require => {
				Parts.push(File_Part(Root, "Require/Binaries.json"));

				Parts.push(File_Part(Root, "Require/Packages.json"));
			},

			Kind::VSCodeSchema => {
				for Relative in [
					"src/vs/editor/common/services/languageFeatures.ts",
					"src/vs/workbench/api/common/extHost.api.impl.ts",
					"src/vs/workbench/api/common/extHost.protocol.ts",
					"src/vscode-dts/vscode.d.ts",
				] {
					Parts.push(Editor_File_Part(&Editor, Relative));
				}
			},

			Kind::VSCodeProcessModel => {
				return crate::Fact::Upstream::VSCodeProcessModel::Input_Digest(
					Root,
				);
			},

			Kind::FeatureArea => {
				Parts.push(Editor_File_Part(&Editor, "product.json"));

				Parts.push(Editor_File_Part(
					&Editor,
					"src/vscode-dts/vscode.d.ts",
				));

				Parts.push(Extension_Manifests_Part(&Editor, false));

				Parts.push(Directory_Part(&Editor, "src/vs/workbench/contrib"));

				Parts.push(Source_Tree_Part(&Editor));
			},
		}

		let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

		Hosted::Stage::Digest_Parts(&Refs)
	}
}

/// Result of one side-pass cache probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
	/// The derivation output rows/files are current for the input digest.
	Hit { Input_Digest: String, Outputs: Vec<Hosted::Stage::Cache::Output> },

	/// The derivation must run.
	Miss {
		Input_Digest: String,

		Cache: Hosted::Stage::Cache_Status,

		Why: Hosted::Stage::Why_Rebuilt,
	},
}

impl Decision {
	/// Whether the derivation and its publish pass can be skipped.
	pub fn Is_Hit(&self) -> bool { matches!(self, Decision::Hit { .. }) }

	/// The semantic input digest this decision was probed with.
	pub fn Input_Digest(&self) -> &str {
		match self {
			Decision::Hit { Input_Digest, .. } => Input_Digest,

			Decision::Miss { Input_Digest, .. } => Input_Digest,
		}
	}

	/// Recorded outputs of a hit (empty on a miss).
	pub fn Outputs(&self) -> &[Hosted::Stage::Cache::Output] {
		match self {
			Decision::Hit { Outputs, .. } => Outputs,

			Decision::Miss { .. } => &[],
		}
	}

	/// Rebuild reason of a miss (`Current` on a hit).
	pub fn Why(&self) -> Hosted::Stage::Why_Rebuilt {
		match self {
			Decision::Hit { .. } => Hosted::Stage::Why_Rebuilt::Current,

			Decision::Miss { Why, .. } => *Why,
		}
	}

	/// Cache outcome of this decision.
	pub fn Cache(&self) -> Hosted::Stage::Cache_Status {
		match self {
			Decision::Hit { .. } => Hosted::Stage::Cache_Status::Hit,

			Decision::Miss { Cache, .. } => *Cache,
		}
	}
}

fn Identity(Kind: Kind, Input_Digest: &str) -> Hosted::Stage::Cache::Identity {
	Hosted::Stage::Cache::Identity::New(
		Namespace,
		Kind.Name(),
		&Kind.Generator(),
	)
	.With_Input(Input_Digest)
	.With_Configuration(&Kind.Configuration_Digest())
}

fn File_Part(Root: &Path, Relative: &str) -> String {
	match Hosted::Digest::Tree::File(&Root.join(Relative)) {
		Ok((Digest, Bytes)) => format!("file={Relative}:{Digest}:{Bytes}"),

		Err(_) => format!("file={Relative}:missing"),
	}
}

fn Directory_Part(Root: &Path, Relative: &str) -> String {
	match Hosted::Digest::Tree::Directory(&Root.join(Relative)) {
		Ok((Digest, Bytes)) => format!("directory={Relative}:{Digest}:{Bytes}"),

		Err(_) => format!("directory={Relative}:missing"),
	}
}

fn Editor_File_Part(Editor: &Path, Relative: &str) -> String {
	match Hosted::Digest::Tree::File(&Editor.join(Relative)) {
		Ok((Digest, Bytes)) => format!("editor={Relative}:{Digest}:{Bytes}"),

		Err(_) => format!("editor={Relative}:missing"),
	}
}

fn Extension_Manifests_Part(Editor: &Path, Include_Server: bool) -> String {
	let Root = Editor.join("extensions");

	let Ok(Entries) = std::fs::read_dir(&Root) else {
		return String::from("extensions=missing");
	};

	let mut Names: Vec<String> = Entries
		.flatten()
		.filter_map(|Each| {
			let Path = Each.path();

			if !Path.is_dir() {
				return None;
			}

			let Name = Path.file_name()?.to_str()?.to_string();

			if Name.starts_with('.') || Name == "node_modules" {
				return None;
			}

			Some(Name)
		})
		.collect();

	Names.sort();

	let mut Parts: Vec<String> = Vec::new();

	for Name in Names {
		let Manifest = Root.join(&Name).join("package.json");

		match Hosted::Digest::Tree::File(&Manifest) {
			Ok((Digest, Bytes)) => {
				Parts.push(format!("manifest={Name}:{Digest}:{Bytes}"));
			},

			Err(_) => Parts.push(format!("manifest={Name}:missing")),
		}

		if Include_Server {
			let Server = Root.join(&Name).join("server").join("package.json");

			match Hosted::Digest::Tree::File(&Server) {
				Ok((Digest, Bytes)) => {
					Parts.push(format!("server={Name}:{Digest}:{Bytes}"));
				},

				Err(_) => Parts.push(format!("server={Name}:missing")),
			}
		}
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	format!("extensions={}", Hosted::Stage::Digest_Parts(&Refs))
}

fn Source_Tree_Part(Editor: &Path) -> String {
	match Hosted::Digest::Tree::Directory(&Editor.join("src")) {
		Ok((Digest, Bytes)) => format!("source={Digest}:{Bytes}"),

		Err(_) => String::from("source=missing"),
	}
}

fn Family_Digest(
	Kind: &Kind,

	Snapshot: &Store::Foundation::Family::Snapshot::FamilySnapshotType,
) -> Option<String> {
	let mut Parts: Vec<String> =
		Vec::with_capacity(Kind.Output_Families().len());

	for Family in Kind.Output_Families() {
		let Digest = Snapshot.Digest(*Family).ok()?;

		Parts.push(format!("{Family}={Digest}"));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Some(Hosted::Stage::Digest_Parts(&Refs))
}

fn Combined_Output_Digest(
	Kind: &Kind,

	Root: &Path,

	Snapshot: &Store::Foundation::Family::Snapshot::FamilySnapshotType,
) -> Option<String> {
	let mut Parts: Vec<String> =
		vec![format!("families={}", Family_Digest(Kind, Snapshot)?)];

	for File in Kind.Output_Files() {
		match Hosted::Digest::Tree::File(&Root.join(File)) {
			Ok((Digest, Bytes)) => {
				Parts.push(format!("file={File}:{Digest}:{Bytes}"));
			},

			Err(_) => return None,
		}
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Some(Hosted::Stage::Digest_Parts(&Refs))
}

fn Outputs_Current(
	Manager: &Hosted::Cache::Manager::Manager,

	Root: &Path,

	Kind: Kind,

	Outputs: &[Hosted::Stage::Cache::Output],

	Snapshot: Option<&Store::Foundation::Family::Snapshot::FamilySnapshotType>,
) -> Hosted::Stage::Cache::Output_State {
	use Hosted::Stage::Cache::Output_State;

	let Some(Snapshot) = Snapshot else {
		return Output_State::Missing;
	};

	if Kind == Kind::ExtensionCatalog {
		if Outputs.len() != 2 {
			return Output_State::Missing;
		}

		let Rows = Outputs.iter().find(|Each| Each.At == Kind.Output_At());

		let Surfaces =
			Outputs.iter().find(|Each| Each.At == Catalog_Surfaces_At);

		let (Some(Rows), Some(Surfaces)) = (Rows, Surfaces) else {
			return Output_State::Changed;
		};

		let Some(Current) = Family_Digest(&Kind, Snapshot) else {
			return Output_State::Missing;
		};

		if Rows.Digest != Current {
			return Output_State::Changed;
		}

		let Decoded =
			Hosted::Stage::Cache::Read_Object(Manager, &Surfaces.Digest)
				.and_then(|Bytes| {
					postcard::from_bytes::<Vec<Store::Inventory::Surface::Type>>(&Bytes).ok()
				});

		if Decoded.is_none() {
			return Output_State::Missing;
		}

		return Output_State::Current;
	}

	if Outputs.len() != 1 || Outputs[0].At != Kind.Output_At() {
		return Output_State::Missing;
	}

	match Combined_Output_Digest(&Kind, Root, Snapshot) {
		Some(Digest) if Digest == Outputs[0].Digest => Output_State::Current,

		Some(_) => Output_State::Changed,

		None => Output_State::Missing,
	}
}

/// Probe one side-pass derivation against the shared stage cache.
pub fn Probe(
	Manager: &Hosted::Cache::Manager::Manager,

	Root: &Path,

	Kind: Kind,

	Input_Digest: &str,

	Snapshot: Option<&Store::Foundation::Family::Snapshot::FamilySnapshotType>,
) -> Decision {
	let Identity = Identity(Kind, Input_Digest);

	let Probed = Hosted::Stage::Cache::Probe(Manager, &Identity, |Outputs| {
		Outputs_Current(Manager, Root, Kind, Outputs, Snapshot)
	});

	let Decision = match Probed {
		Hosted::Stage::Cache::Probe::Hit(Marker) => {
			if Marker.Stage != Stage {
				Decision::Miss {
					Input_Digest: Input_Digest.to_string(),

					Cache: Hosted::Stage::Cache_Status::Miss,

					Why: Hosted::Stage::Why_Rebuilt::Unknown,
				}
			} else {
				Decision::Hit {
					Input_Digest: Input_Digest.to_string(),

					Outputs: Marker.Outputs,
				}
			}
		},

		Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
			Decision::Miss {
				Input_Digest: Input_Digest.to_string(),

				Cache,

				Why,
			}
		},
	};

	Decision
}

/// Record one successfully published side-pass derivation in the stage cache.
pub fn Record(
	Manager: &Hosted::Cache::Manager::Manager,

	Root: &Path,

	Kind: Kind,

	Input_Digest: &str,

	Snapshot: Option<&Store::Foundation::Family::Snapshot::FamilySnapshotType>,

	Catalog_Surfaces: Option<&[Store::Inventory::Surface::Type]>,
) -> bool {
	let Some(Snapshot) = Snapshot else {
		return false;
	};

	let Identity = Identity(Kind, Input_Digest);

	if Kind == Kind::ExtensionCatalog {
		let Some(Family) = Family_Digest(&Kind, Snapshot) else {
			return false;
		};

		let Surfaces = Catalog_Surfaces.unwrap_or(&[]);

		let Ok(Bytes) = postcard::to_allocvec(&Surfaces) else {
			return false;
		};

		let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		let Outputs = vec![
			Hosted::Stage::Cache::Output {
				At: Kind.Output_At(),

				Digest: Family,
			},
			Hosted::Stage::Cache::Output {
				At: Catalog_Surfaces_At.to_string(),

				Digest,
			},
		];

		let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

		let Marker = Hosted::Stage::Cache::Marker::New(
			Stage,
			&Identity,
			&Output_Digest,
			Outputs,
		);

		let Bytes_For = Bytes;

		return Hosted::Stage::Cache::Record_With(
			Manager,
			Root,
			&Identity,
			&Marker,
			|Each| {
				if Each.At == Catalog_Surfaces_At {
					Some(Bytes_For.clone())
				} else {
					None
				}
			},
		);
	}

	let Some(Digest) = Combined_Output_Digest(&Kind, Root, Snapshot) else {
		return false;
	};

	let Outputs =
		vec![Hosted::Stage::Cache::Output { At: Kind.Output_At(), Digest }];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Stage,
		&Identity,
		&Output_Digest,
		Outputs,
	);

	Hosted::Stage::Cache::Record(Manager, Root, &Identity, &Marker)
}

/// Decode the cached ExtensionCatalog surfaces from a hit decision's outputs.
pub fn Cached_Surfaces(
	Manager: &Hosted::Cache::Manager::Manager,

	Outputs: &[Hosted::Stage::Cache::Output],
) -> Option<Vec<Store::Inventory::Surface::Type>> {
	let Surfaces =
		Outputs.iter().find(|Each| Each.At == Catalog_Surfaces_At)?;

	let Bytes = Hosted::Stage::Cache::Read_Object(Manager, &Surfaces.Digest)?;

	postcard::from_bytes(&Bytes).ok()
}

/// Typed counters for one Rest Fact side-pass cache pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
	/// Verified cache hits whose derivation and publish were skipped.
	pub Hits: u64,

	/// Cache misses that ran the derivation and publish path.
	pub Misses: u64,

	/// Side-pass derivations executed (misses plus a re-derived Catalog
	/// fallback).
	pub Derived: u64,

	/// Side-pass kinds published by a committed batched transaction.
	pub Published: u64,

	/// Cache entries, temp files and objects removed by pruning.
	pub Pruned: u64,
}

impl Summary {
	/// Render one tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"hits={} misses={} derived={} published={} pruned={}",
			self.Hits, self.Misses, self.Derived, self.Published, self.Pruned
		)
	}
}

/// Process-local holder of the latest Rest Fact side-pass cache summary.
#[derive(Default)]
pub struct Counters {
	Latest: std::sync::Mutex<Option<Summary>>,
}

impl Counters {
	/// Replace the shared snapshot with one completed side-pass cache pass.
	pub fn Record(&self, Summary: &Summary) {
		*self.Latest.lock().unwrap_or_else(Hosted::Poison::Recover::Fn) =
			Some(Summary.clone());
	}

	/// Clone the latest recorded summary, when any pass recorded one.
	pub fn Snapshot(&self) -> Option<Summary> {
		self.Latest.lock().unwrap_or_else(Hosted::Poison::Recover::Fn).clone()
	}

	/// Forget the recorded snapshot.
	pub fn Clear(&self) {
		*self.Latest.lock().unwrap_or_else(Hosted::Poison::Recover::Fn) = None;
	}
}

/// The one process-global side-pass cache metrics holder.
pub fn Shared() -> &'static Counters {
	static Instance: std::sync::OnceLock<Counters> = std::sync::OnceLock::new();

	Instance.get_or_init(Counters::default)
}

/// Record and return the zero summary for a whole-stage Fact cache hit.
///
/// A whole-stage `Fact::Stage` hit returns before any side-pass probe or
/// publish, so this run reports zero hits/misses/derived/published/pruned;
/// recording it keeps the process-local Performance snapshot from retaining a
/// stale earlier side-pass run.
pub fn Record_Stage_Hit() -> Summary {
	let Empty = Summary::default();

	Shared().Record(&Empty);

	Empty
}

fn Collect_Dead(
	Manager: &Hosted::Cache::Manager::Manager,

	Dead: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool,
) -> Hosted::Cache::Collect::Report {
	Hosted::Stage::Cache::Collect_With_Dead(Manager, None, Dead)
}

/// Bounded GC of stale side-pass markers and cached surface objects.
///
/// Evicts markers in the side-pass namespace that are corrupt, belong to a
/// removed kind, carry a stale generator/configuration/input identity or an
/// envelope key that disagrees with its payload, or whose recorded output
/// families, generated files or cached surfaces object are no longer current;
/// then sweeps unreferenced objects/trees and temp files through
/// the shared stage-cache collection under the manager's limits. A valid kind
/// missing from `Inputs` is kept so a partial input set cannot wipe unrelated
/// kinds; entries in other stage-cache namespaces are never named by the dead
/// predicate.
pub fn Prune(
	Manager: &Hosted::Cache::Manager::Manager,

	Root: &Path,

	Inputs: &[(Kind, String)],

	Snapshot: Option<&Store::Foundation::Family::Snapshot::FamilySnapshotType>,
) -> Hosted::Cache::Collect::Report {
	let Dead = |Entry: &Hosted::Cache::Entry::Entry| -> bool {
		if Entry.Namespace != Namespace {
			return false;
		}

		let Some(Kind) = Kind::All()
			.into_iter()
			.find(|Each| Each.Name() == Entry.Name.as_str())
		else {
			return true;
		};

		let Some(Input) = Inputs
			.iter()
			.find(|(Each, _)| *Each == Kind)
			.map(|(_, Input)| Input.as_str())
		else {
			// A partial input set must never wipe markers for unlisted kinds;
			// removed kinds are still dead through the closed Kind set above.
			return false;
		};

		let Ok(Marker) = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
			Entry.Payload.clone(),
		) else {
			return true;
		};

		let Expected = Identity(Kind, Input);

		if Marker.Stage != Stage
			|| !Marker.Matches(&Expected)
			|| Marker.Outputs.is_empty()
			|| Marker.Output_Digest
				!= Hosted::Stage::Cache::Digest_Outputs(&Marker.Outputs)
		{
			return true;
		}

		let Ok(Key) = Expected.Key() else {
			return true;
		};

		if !Entry.Matches(&Key) {
			return true;
		}

		match Snapshot {
			Some(Snapshot) => {
				Outputs_Current(
					Manager,
					Root,
					Kind,
					&Marker.Outputs,
					Some(Snapshot),
				) != Hosted::Stage::Cache::Output_State::Current
			},

			None => false,
		}
	};

	Collect_Dead(Manager, &Dead)
}

/// Explicitly invalidate every side-pass marker and sweep cached objects.
///
/// Hook for store shard migration/compaction or owner/schema changes that may
/// rewrite output rows or shard layout; output row changes and shard manifest
/// schema changes also invalidate automatically through `Outputs_Current` and
/// `Configuration_Digest`. Best effort: collection never fails the caller.
pub fn Invalidate(
	Manager: &Hosted::Cache::Manager::Manager,
) -> Hosted::Cache::Collect::Report {
	let Dead =
		|Entry: &Hosted::Cache::Entry::Entry| Entry.Namespace == Namespace;

	Collect_Dead(Manager, &Dead)
}

/// Explicitly invalidate one side-pass kind's marker and sweep cached objects.
pub fn Invalidate_Kind(
	Manager: &Hosted::Cache::Manager::Manager,

	Kind: Kind,
) -> Hosted::Cache::Collect::Report {
	let Name = Kind.Name();

	let Dead = move |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == Namespace && Entry.Name.as_str() == Name
	};

	Collect_Dead(Manager, &Dead)
}

use std::path::Path;
