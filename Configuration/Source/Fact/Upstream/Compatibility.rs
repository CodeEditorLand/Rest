//! # Fact::Upstream::Compatibility: typed old-version compatibility overlays
//!
//! ## Contract
//!
//! - `Category` is the closed set of VS Code surface families an overlay
//!   compares: API declaration, channel, command, context key, contribution,
//!   protocol method, provider and service.
//! - `Member { Category, Key, Digest }`: one fact-derived member from an
//!   upstream snapshot; `Digest` is the member's content digest when known
//!   (empty for key-only rows).
//! - `Diff(Old, New, Renames) -> Vec<ChangeRow>`: deterministic typed diff of
//!   two fact-derived member sets: `Added`, `Removed`, `Renamed` (through an
//!   explicit rename pair in the same category), `Changed` (same key, different
//!   non-empty digest) or `Unchanged`.
//! - `Evaluate(Change, Fallbacks) -> Decision`: typed compatibility gate:
//!   `Unchanged`/`Added`/`Renamed` are `Supported`; `Removed`/`Changed` are
//!   `Fallback { Fallback }` when the fallback map names the member, otherwise
//!   `Unsupported { Reason }`.
//! - `Compare(Old, New, Renames, Fallbacks) -> Overlay`: both snapshots carry
//!   their upstream version/digest and the overlay carries every change with
//!   its decision, so older upstream versions are compared against the current
//!   facts without any version table.
//! - `MUST NOT` author member rows: callers project members from
//!   `Store::Upstream` facts; this module only classifies and decides.
//!
//! ## Limits
//!
//! - Renames are not guessed: only explicit `Renames` pairs are classified
//!   `Renamed`; anything else is `Removed` + `Added`.
//! - Pure in-memory classification; publishing overlay rows to redb or folding
//!   them into `SurfaceDescriptor` rows belongs to the Surface derivation
//!   owner.

/// One VS Code surface family an overlay compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
	APIDeclaration,

	Channel,

	Command,

	ContextKey,

	Contribution,

	ProtocolMethod,

	Provider,

	Service,
}

impl Category {
	/// Stable kebab-case key of one category.
	pub fn Key(&self) -> &'static str {
		match self {
			Category::APIDeclaration => "api-declaration",

			Category::Channel => "channel",

			Category::Command => "command",

			Category::ContextKey => "context-key",

			Category::Contribution => "contribution",

			Category::ProtocolMethod => "protocol-method",

			Category::Provider => "provider",

			Category::Service => "service",
		}
	}
}

/// The change class of one compared member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
	Added,

	Changed,

	Removed,

	Renamed,

	Unchanged,
}

impl Change {
	/// Stable kebab-case key of one change class.
	pub fn Key(&self) -> &'static str {
		match self {
			Change::Added => "added",

			Change::Changed => "changed",

			Change::Removed => "removed",

			Change::Renamed => "renamed",

			Change::Unchanged => "unchanged",
		}
	}
}

/// One fact-derived member of an upstream snapshot.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Member {
	pub Category: Category,

	pub Key: String,

	/// Content digest of the member when known; empty for key-only rows.
	pub Digest: String,
}

/// One compared member change.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChangeRow {
	pub Category: Category,

	/// Stable address of the member in the newer snapshot (or old key when
	/// removed).
	pub Key: String,

	pub Change: Change,

	/// Old key for `Renamed`/`Changed`/`Unchanged`/`Removed`; empty for
	/// `Added`.
	pub OldKey: String,

	/// New key for `Renamed`/`Changed`/`Unchanged`/`Added`; empty for
	/// `Removed`.
	pub NewKey: String,
}

/// Typed compatibility decision for one change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
	Supported,

	Fallback { Fallback: String },

	Unsupported { Reason: String },
}

/// One change with its typed compatibility decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayRow {
	pub Change: ChangeRow,

	pub Decision: Decision,
}

/// One fact-derived upstream snapshot identity and member set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	pub Root: String,

	pub Version: String,

	pub Commit: String,

	pub Digest: String,

	pub Members: Vec<Member>,
}

/// Typed compatibility overlay between two upstream snapshots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlay {
	pub OldVersion: String,

	pub NewVersion: String,

	pub OldDigest: String,

	pub NewDigest: String,

	pub Rows: Vec<OverlayRow>,
}

fn Member_Key(Category: Category, Key: &str) -> String {
	format!("{}|{}", Category.Key(), Key)
}

/// Diff two fact-derived member sets; `Renames` maps `(Category key, old key,
/// new key)`.
pub fn Diff(
	Old: &[Member],

	New: &[Member],

	Renames: &[(&str, &str, &str)],
) -> Vec<ChangeRow> {
	let mut Old_Map: BBTreeMap<String, &Member> = BBTreeMap::new();

	for Each in Old {
		Old_Map.insert(Member_Key(Each.Category, &Each.Key), Each);
	}

	let mut New_Map: BBTreeMap<String, &Member> = BBTreeMap::new();

	for Each in New {
		New_Map.insert(Member_Key(Each.Category, &Each.Key), Each);
	}

	let mut Rows: Vec<ChangeRow> = Vec::new();

	let mut Consumed: BBTreeSet<String> = BBTreeSet::new();

	for (Map_Key, Old_Member) in &Old_Map {
		if let Some(New_Member) = New_Map.get(Map_Key) {
			let Change = if !Old_Member.Digest.is_empty()
				&& !New_Member.Digest.is_empty()
				&& Old_Member.Digest != New_Member.Digest
			{
				Change::Changed
			} else {
				Change::Unchanged
			};

			Rows.push(ChangeRow {
				Category: Old_Member.Category,

				Key: Old_Member.Key.clone(),

				Change,

				OldKey: Old_Member.Key.clone(),

				NewKey: New_Member.Key.clone(),
			});

			continue;
		}

		let Renamed_To = Renames.iter().find(|(Category, From, _)| {
			*Category == Old_Member.Category.Key()
				&& *From == Old_Member.Key.as_str()
		});

		if let Some((_, _, To)) = Renamed_To {
			let New_Key = Member_Key(Old_Member.Category, To);

			if New_Map.contains_key(&New_Key) {
				Consumed.insert(New_Key);

				Rows.push(ChangeRow {
					Category: Old_Member.Category,

					Key: (*To).to_string(),

					Change: Change::Renamed,

					OldKey: Old_Member.Key.clone(),

					NewKey: (*To).to_string(),
				});

				continue;
			}
		}

		Rows.push(ChangeRow {
			Category: Old_Member.Category,

			Key: Old_Member.Key.clone(),

			Change: Change::Removed,

			OldKey: Old_Member.Key.clone(),

			NewKey: String::new(),
		});
	}

	for (Map_Key, New_Member) in &New_Map {
		if Old_Map.contains_key(Map_Key) || Consumed.contains(Map_Key) {
			continue;
		}

		Rows.push(ChangeRow {
			Category: New_Member.Category,

			Key: New_Member.Key.clone(),

			Change: Change::Added,

			OldKey: String::new(),

			NewKey: New_Member.Key.clone(),
		});
	}

	Rows.sort();

	Rows
}

/// Evaluate one change against the fallback map `(Category key, member key,
/// fallback)`.
pub fn Evaluate(
	Change: &ChangeRow,

	Fallbacks: &[(&str, &str, &str)],
) -> Decision {
	match Change.Change {
		Change::Unchanged | Change::Added | Change::Renamed => {
			Decision::Supported
		},

		Change::Removed | Change::Changed => {
			let Found = Fallbacks.iter().find(|(Category, Key, _)| {
				*Category == Change.Category.Key()
					&& (*Key == Change.Key.as_str()
						|| *Key == Change.OldKey.as_str())
			});

			match Found {
				Some((_, _, Fallback)) if !Fallback.trim().is_empty() => {
					Decision::Fallback { Fallback: (*Fallback).to_string() }
				},

				_ => {
					Decision::Unsupported {
						Reason: format!(
							"{} {} changed ({}) with no compatibility fallback",
							Change.Category.Key(),
							Change.Key,
							Change.Change.Key()
						),
					}
				},
			}
		},
	}
}

/// Evaluate one fact-derived configuration setting symbol against the active
/// model: a present key is `Supported`; an absent key is classified as a
/// removed `contribution` member so declared fallbacks apply and an
/// unfallbacked absence is `Unsupported` instead of failing the fact or
/// artifact stage.
pub fn Evaluate_Setting(
	Symbol: &str,

	Present_Key: Option<&str>,

	Renames: &[(&str, &str, &str)],

	Fallbacks: &[(&str, &str, &str)],
) -> Decision {
	if Present_Key.is_some() {
		return Decision::Supported;
	}

	let Change = ChangeRow {
		Category: Category::Contribution,

		Key: Symbol.to_string(),

		Change: Change::Removed,

		OldKey: Symbol.to_string(),

		NewKey: String::new(),
	};

	let Renamed_To = Renames.iter().find(|(Kind, From, _)| {
		*Kind == Category::Contribution.Key() && *From == Symbol
	});

	match Renamed_To {
		Some((_, _, To)) => {
			let Renamed = ChangeRow {
				Category: Category::Contribution,

				Key: (*To).to_string(),

				Change: Change::Renamed,

				OldKey: Symbol.to_string(),

				NewKey: (*To).to_string(),
			};

			Evaluate(&Renamed, Fallbacks)
		},

		None => Evaluate(&Change, Fallbacks),
	}
}

/// Compare two fact-derived snapshots and gate every change.
pub fn Compare(
	Old: &Snapshot,

	New: &Snapshot,

	Renames: &[(&str, &str, &str)],

	Fallbacks: &[(&str, &str, &str)],
) -> Overlay {
	let Rows: Vec<OverlayRow> = Diff(&Old.Members, &New.Members, Renames)
		.into_iter()
		.map(|Change| {
			let Decision = Evaluate(&Change, Fallbacks);

			OverlayRow { Change, Decision }
		})
		.collect();

	Overlay {
		OldVersion: Old.Version.clone(),

		NewVersion: New.Version.clone(),

		OldDigest: Old.Digest.clone(),

		NewDigest: New.Digest.clone(),

		Rows,
	}
}

/// One typed upstream contract row body: identity or compatibility change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpstreamFact {
	Identity(super::Identity::Upstream),

	Change(OverlayRow),
}

/// The canonical Kind subject for upstream identity/compatibility Container
/// rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpstreamFactKind;

impl Kind for UpstreamFactKind {
	type Body = UpstreamFact;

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

	type Facets = Facets;

	const Name: &'static str = "UpstreamCompatibility";

	fn Columns() -> &'static [&'static str] {
		&["Category", "Key", "Change", "OldKey", "NewKey", "Decision"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		match Row {
			UpstreamFact::Identity(Identity) => {
				if Identity.Root.trim().is_empty() {
					Err(String::from(
						"upstream identity node has an empty root",
					))
				} else {
					Ok(())
				}
			},

			UpstreamFact::Change(Change) => {
				if Change.Change.Key.trim().is_empty() {
					Err(String::from("upstream change node has an empty key"))
				} else {
					Ok(())
				}
			},
		}
	}
}

/// One typed upstream identity/compatibility Container row.
pub type UpstreamRow = Container<UpstreamFactKind>;

fn Compatibility_Facet(ID: &str, Value: &str, Source: &str) -> Facet {
	let Facet_ID = format!("{ID}/Compatibility");

	Facet::From_Body(
		Facet_ID.clone(),
		FacetRow::Struct {
			ID: Facet_ID,
			Facet: NoticeFacet::Enum::Compatibility,
			Subject: ID.to_string(),
			Name: String::from("Compatibility"),
			Value: Value.to_string(),
			Source: Source.to_string(),
			Provenance: String::from("Rest.Fact.Upstream.Compatibility"),
			Weight: 1,
		},
	)
}

/// Stable node identity of one snapshot identity node.
#[inline]
#[must_use]
pub fn Identity_ID(Snapshot: &Snapshot, Label: &str) -> String {
	let Anchor = if Snapshot.Version.trim().is_empty() {
		Snapshot.Digest.as_str()
	} else {
		Snapshot.Version.as_str()
	};

	format!("Upstream/{Label}@{Anchor}")
}

/// One identity Container row carrying the resolved upstream identity.
#[must_use]
pub fn Identity_Row(Snapshot: &Snapshot, Label: &str) -> UpstreamRow {
	let ID = Identity_ID(Snapshot, Label);

	let Origin = Origin_Of_Upstream(
		"Rest.Fact.Upstream.Compatibility",
		&Snapshot.Version,
		&Snapshot.Digest,
	);

	let mut Row: UpstreamRow = Wrap(
		ID.clone(),
		UpstreamFact::Identity(super::Identity::Upstream {
			Root: Snapshot.Root.clone(),
			Version: Snapshot.Version.clone(),
			Commit: Snapshot.Commit.clone(),
			Digest: Snapshot.Digest.clone(),
		}),
		RuleFields::default(),
		Origin,
	);

	Row.Facets.Insert(Compatibility_Facet(&ID, Label, &Snapshot.Root));

	Row
}

/// Stable node identity of one overlay change row.
#[inline]
#[must_use]
pub fn Change_ID(Change: &ChangeRow) -> String {
	format!(
		"UpstreamChange/{}:{}:{}",
		Change.Category.Key(),
		Change.Key,
		Change.Change.Key()
	)
}

/// One change Container row carrying its typed overlay row and decision.
#[must_use]
pub fn Change_Row(Row: &OverlayRow) -> UpstreamRow {
	let ID = Change_ID(&Row.Change);

	let Origin = Origin_Of_Upstream("Rest.Fact.Upstream.Compatibility", "", "");

	let mut Container: UpstreamRow = Wrap(
		ID.clone(),
		UpstreamFact::Change(Row.clone()),
		RuleFields::default(),
		Origin,
	);

	Container.Facets.Insert(Compatibility_Facet(
		&ID,
		&Decision_Label(&Row.Decision),
		"Rest.Fact.Upstream.Compatibility",
	));

	Container
}

/// Decision label used on guard links.
#[inline]
#[must_use]
pub fn Decision_Label(Decision: &Decision) -> String {
	match Decision {
		Decision::Supported => String::from("Supported"),

		Decision::Fallback { Fallback } => format!("Fallback:{Fallback}"),

		Decision::Unsupported { Reason } => format!("Unsupported:{Reason}"),
	}
}

/// Wrap the old/new identities and every overlay row as
/// `Container<UpstreamFactKind>` rows.
#[must_use]
pub fn Upstream_Rows(
	Old: &Snapshot,

	New: &Snapshot,

	Overlay: &Overlay,
) -> Vec<UpstreamRow> {
	let mut Out: Vec<UpstreamRow> = Vec::with_capacity(2 + Overlay.Rows.len());

	Out.push(Identity_Row(Old, "old"));

	Out.push(Identity_Row(New, "new"));

	for Row in &Overlay.Rows {
		Out.push(Change_Row(Row));
	}

	Out
}

/// Identity graph: old and new upstream version Container rows with one
/// `Versions` Link.
#[must_use]
pub fn Identity_Graph(Old: &Snapshot, New: &Snapshot) -> ContainerGraph {
	let Old_ID = Identity_ID(Old, "old");

	let New_ID = Identity_ID(New, "new");

	let Link = Link::<Versions>::New(
		Old_ID.clone(),
		New_ID.clone(),
		format!("{} -> {}", Old.Version, New.Version),
	);

	ContainerGraph {
		Containers: vec![
			ContainerRef::Resolved(Old_ID, UpstreamFactKind::Name.to_string()),
			ContainerRef::Resolved(New_ID, UpstreamFactKind::Name.to_string()),
		],

		Links: vec![Link.Body],
	}
}

/// Overlay graph: the new upstream identity Container row plus one change
/// Container row per overlay row, each guarded by a `Guards` Link labelled with
/// its typed decision.
#[must_use]
pub fn Overlay_Graph(New: &Snapshot, Overlay: &Overlay) -> ContainerGraph {
	let Identity = Identity_ID(New, "new");

	let mut Containers: Vec<ContainerRef> =
		Vec::with_capacity(1 + Overlay.Rows.len());

	Containers.push(ContainerRef::Resolved(
		Identity.clone(),
		UpstreamFactKind::Name.to_string(),
	));

	let mut Links: Vec<RelationRow::Struct> =
		Vec::with_capacity(Overlay.Rows.len());

	for Row in &Overlay.Rows {
		let Change = Change_ID(&Row.Change);

		let Edge = Link::<Guards>::New(
			Change.clone(),
			Identity.clone(),
			Decision_Label(&Row.Decision),
		);

		Links.push(Edge.Body);

		Containers.push(ContainerRef::Resolved(
			Change,
			UpstreamFactKind::Name.to_string(),
		));
	}

	ContainerGraph { Containers, Links }
}

/// Validate the overlay Container rows and Links through the canonical
/// ContainerGraph.
pub fn Evaluate_Overlay(
	New: &Snapshot,

	Overlay: &Overlay,
) -> Result<ContainerGraph, String> {
	Identity_Row(New, "new").Validate()?;

	let Identity = Identity_ID(New, "new");

	let mut Containers: Vec<ContainerRef> =
		Vec::with_capacity(1 + Overlay.Rows.len());

	Containers.push(ContainerRef::Resolved(
		Identity.clone(),
		UpstreamFactKind::Name.to_string(),
	));

	let mut Links: Vec<RelationRow::Struct> =
		Vec::with_capacity(Overlay.Rows.len());

	for Row in &Overlay.Rows {
		Change_Row(Row).Validate()?;

		let Change = Change_ID(&Row.Change);

		let Edge = Link::<Guards>::New(
			Change.clone(),
			Identity.clone(),
			Decision_Label(&Row.Decision),
		);

		Links.push(Edge.Body);

		Containers.push(ContainerRef::Resolved(
			Change,
			UpstreamFactKind::Name.to_string(),
		));
	}

	let Graph = ContainerGraph { Containers, Links };

	Graph.Validate()?;

	Ok(Graph)
}

/// Build a member snapshot from one stored fact snapshot manifest identity.
pub fn Snapshot_From_Manifest(
	Manifest: &Hosted::FactSnapshot::Manifest,

	Members: Vec<Member>,
) -> Snapshot {
	Snapshot {
		Root: Manifest.Upstream.Root.clone(),

		Version: Manifest.Upstream.Version.clone(),

		Commit: Manifest.Upstream.Commit.clone(),

		Digest: Manifest.Upstream.Digest.clone(),

		Members,
	}
}

/// Compare two stored fact snapshot manifests (active vs archived version) with
/// their fact-derived members.
pub fn Compare_Manifests(
	Old: &Hosted::FactSnapshot::Manifest,

	Old_Members: Vec<Member>,

	New: &Hosted::FactSnapshot::Manifest,

	New_Members: Vec<Member>,

	Renames: &[(&str, &str, &str)],

	Fallbacks: &[(&str, &str, &str)],
) -> Overlay {
	Compare(
		&Snapshot_From_Manifest(Old, Old_Members),
		&Snapshot_From_Manifest(New, New_Members),
		Renames,
		Fallbacks,
	)
}

#[cfg(test)]
mod Test {
	use Common::Notice::RelationKind;

	use super::{
		Category,
		Change,
		Compare,
		Decision,
		Diff,
		Evaluate,
		Evaluate_Overlay,
		Evaluate_Setting,
		Identity_Graph,
		Member,
		Snapshot,
	};

	fn Member_Of(Category: Category, Key: &str, Digest: &str) -> Member {
		Member { Category, Key: Key.to_string(), Digest: Digest.to_string() }
	}

	#[test]
	fn diff_classifies_added_removed_renamed_changed_and_unchanged() {
		let Old = vec![
			Member_Of(Category::ProtocolMethod, "mainThreadKeep", "a"),
			Member_Of(Category::ProtocolMethod, "mainThreadRenameMe", "b"),
			Member_Of(Category::ProtocolMethod, "mainThreadDropMe", "c"),
			Member_Of(Category::Service, "changedService", "d"),
		];

		let New = vec![
			Member_Of(Category::ProtocolMethod, "mainThreadKeep", "a"),
			Member_Of(Category::ProtocolMethod, "mainThreadRenamed", "b"),
			Member_Of(Category::Service, "changedService", "e"),
			Member_Of(Category::Channel, "newChannel", "f"),
		];

		let Rows = Diff(
			&Old,
			&New,
			&[("protocol-method", "mainThreadRenameMe", "mainThreadRenamed")],
		);

		let Find = |Category: Category, Key: &str| {
			Rows.iter()
				.find(|Each| Each.Category == Category && Each.Key == Key)
				.map(|Each| Each.Change)
		};

		assert_eq!(
			Find(Category::ProtocolMethod, "mainThreadKeep"),
			Some(Change::Unchanged)
		);

		assert_eq!(
			Find(Category::ProtocolMethod, "mainThreadRenamed"),
			Some(Change::Renamed)
		);

		assert_eq!(
			Find(Category::ProtocolMethod, "mainThreadDropMe"),
			Some(Change::Removed)
		);

		assert_eq!(
			Find(Category::Service, "changedService"),
			Some(Change::Changed)
		);

		assert_eq!(Find(Category::Channel, "newChannel"), Some(Change::Added));

		assert_eq!(
			Diff(
				&Old,
				&New,
				&[(
					"protocol-method",
					"mainThreadRenameMe",
					"mainThreadRenamed"
				)]
			),
			Rows
		);
	}

	#[test]
	fn gate_supports_added_renamed_and_falls_back_or_refuses_removed_changed() {
		let Old = vec![Member_Of(Category::Service, "removedService", "a")];

		let New = vec![Member_Of(Category::Channel, "addedChannel", "b")];

		let Rows = Diff(&Old, &New, &[]);

		let Removed = Rows
			.iter()
			.find(|Each| Each.Change == Change::Removed)
			.expect("removed row");

		let Added = Rows
			.iter()
			.find(|Each| Each.Change == Change::Added)
			.expect("added row");

		assert_eq!(Evaluate(Added, &[]), Decision::Supported);

		assert!(matches!(Evaluate(Removed, &[]), Decision::Unsupported { .. }));

		assert_eq!(
			Evaluate(
				Removed,
				&[("service", "removedService", "stockFallback")]
			),
			Decision::Fallback { Fallback: String::from("stockFallback") }
		);

		let Overlay = Compare(
			&Snapshot {
				Root: String::from("Upstream"),
				Version: String::from("1.80.0"),
				Commit: String::new(),
				Digest: String::from("old"),
				Members: Old,
			},
			&Snapshot {
				Root: String::from("Upstream"),
				Version: String::from("1.152.0"),
				Commit: String::new(),
				Digest: String::from("new"),
				Members: New,
			},
			&[],
			&[("service", "removedService", "stockFallback")],
		);

		assert_eq!(Overlay.OldVersion, "1.80.0");

		assert_eq!(Overlay.NewVersion, "1.152.0");

		assert_eq!(Overlay.Rows.len(), 2);
	}

	#[test]
	fn overlay_projects_into_canonical_container_graph() {
		let Old = Snapshot {
			Root: String::from("Upstream"),

			Version: String::from("1.80.0"),

			Commit: String::new(),

			Digest: String::from("old"),

			Members: vec![Member_Of(Category::Service, "removedService", "a")],
		};

		let New = Snapshot {
			Root: String::from("Upstream"),

			Version: String::from("1.152.0"),

			Commit: String::new(),

			Digest: String::from("new"),

			Members: vec![Member_Of(Category::Channel, "addedChannel", "b")],
		};

		let Overlay = Compare(
			&Old,
			&New,
			&[],
			&[("service", "removedService", "stockFallback")],
		);

		let Identities = Identity_Graph(&Old, &New);

		assert!(Identities.Validate().is_ok());

		assert!(Identities.Is_Acyclic());

		assert!(Identities.Containers.len() >= 2);

		assert!(
			Identities
				.Links
				.iter()
				.all(|Link| Link.Relation == RelationKind::Enum::Versions)
		);

		let Graph =
			Evaluate_Overlay(&New, &Overlay).expect("overlay graph evaluates");

		assert!(Graph.Validate().is_ok());

		assert!(
			Graph
				.Links
				.iter()
				.all(|Link| Link.Relation == RelationKind::Enum::Guards)
		);

		assert!(Graph.Containers.len() > 1);

		assert!(!Graph.Links.is_empty());

		let Mutated = Overlay_With_Empty_Key();

		assert!(Evaluate_Overlay(&New, &Mutated).is_err());
	}

	fn Overlay_With_Empty_Key() -> super::Overlay {
		let mut Overlay = Compare(
			&Snapshot {
				Root: String::from("Upstream"),
				Version: String::from("1"),
				Commit: String::new(),
				Digest: String::from("old"),
				Members: vec![],
			},
			&Snapshot {
				Root: String::from("Upstream"),
				Version: String::from("2"),
				Commit: String::new(),
				Digest: String::from("new"),
				Members: vec![Member_Of(Category::Service, "x", "a")],
			},
			&[],
			&[],
		);

		if let Some(Row) = Overlay.Rows.first_mut() {
			Row.Change.Key.clear();
		}

		Overlay
	}

	fn Sample_Upstream_Rows() -> Vec<super::UpstreamRow> {
		let Old = Snapshot {
			Root: String::from("Upstream"),

			Version: String::from("1.0.0"),

			Commit: String::new(),

			Digest: String::from("old"),

			Members: vec![Member_Of(Category::Service, "removedService", "a")],
		};

		let New = Snapshot {
			Root: String::from("Upstream"),

			Version: String::from("2.0.0"),

			Commit: String::new(),

			Digest: String::from("new"),

			Members: vec![Member_Of(Category::Channel, "addedChannel", "b")],
		};

		let Overlay = Compare(
			&Old,
			&New,
			&[],
			&[("service", "removedService", "stockFallback")],
		);

		super::Upstream_Rows(&Old, &New, &Overlay)
	}

	crate::Define_Rest_Law_Test!(
		Law_Upstream_Compatibility_Rows,
		Sample_Upstream_Rows,
		super::UpstreamFactKind
	);

	#[test]
	fn setting_symbol_presence_uses_typed_compatibility_decisions() {
		assert_eq!(
			Evaluate_Setting(
				"ChatAIDisabledSettingId",
				Some("chat.disableAIFeatures"),
				&[],
				&[]
			),
			Decision::Supported
		);

		assert!(matches!(
			Evaluate_Setting("ChatAIDisabledSettingId", None, &[], &[]),
			Decision::Unsupported { .. }
		));

		assert_eq!(
			Evaluate_Setting(
				"ChatAIDisabledSettingId",
				None,
				&[("contribution", "ChatAIDisabledSettingId", "chat.renamed")],
				&[]
			),
			Decision::Supported
		);

		assert_eq!(
			Evaluate_Setting(
				"ChatAIDisabledSettingId",
				None,
				&[],
				&[("contribution", "ChatAIDisabledSettingId", "skip")]
			),
			Decision::Fallback { Fallback: String::from("skip") }
		);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::{
	Notice::{
		AbilityFields,
		Channel,
		Container,
		ContainerGraph,
		ContainerMeasure,
		ContainerRef,
		ContextFields,
		Facet,
		FacetRow,
		Facets,
		Guards,
		Kind,
		LayoutFields,
		Link,
		LinkFields,
		NoFacets,
		NoticeFacet,
		NoticeStatus,
		OriginFields,
		RelationKind,
		RelationRow,
		RuleFields,
		ShapeFields,
		StoreFields,
		Versions,
		ViewFields,
		WireFields,
	},
	NoticeSupport::{Origin_Of_Upstream, Wrap},
};
