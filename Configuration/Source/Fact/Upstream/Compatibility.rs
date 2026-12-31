//! # Fact::Upstream::Compatibility: typed old-version compatibility overlays
//!
//! ## Contract
//!
//! - `Category` is the closed set of VS Code surface families an overlay
//!   compares: API declaration, channel, command, context key, contribution,
//!   protocol method, provider and service.
//! - `Member { Category, Key, Digest }`: one fact-derived member from an
//!   upstream snapshot; `Digest` is the member's content digest when known (empty
//!   for key-only rows).
//! - `Diff(Old, New, Renames) -> Vec<ChangeRow>`: deterministic typed diff of two
//!   fact-derived member sets: `Added`, `Removed`, `Renamed` (through an explicit
//!   rename pair in the same category), `Changed` (same key, different
//!   non-empty digest) or `Unchanged`.
//! - `Evaluate(Change, Fallbacks) -> Decision`: typed compatibility gate:
//!   `Unchanged`/`Added`/`Renamed` are `Supported`; `Removed`/`Changed` are
//!   `Fallback { Fallback }` when the fallback map names the member, otherwise
//!   `Unsupported { Reason }`.
//! - `Compare(Old, New, Renames, Fallbacks) -> Overlay`: both snapshots carry
//!   their upstream version/digest and the overlay carries every change with its
//!   decision, so older upstream versions are compared against the current
//!   facts without any version table.
//! - `MUST NOT` author member rows: callers project members from
//!   `Store::Upstream` facts; this module only classifies and decides.
//!
//! ## Limits
//!
//! - Renames are not guessed: only explicit `Renames` pairs are classified
//!   `Renamed`; anything else is `Removed` + `Added`.
//! - Pure in-memory classification; publishing overlay rows to redb or folding
//!   them into `SurfaceDescriptor` rows belongs to the Surface derivation owner.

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
	pub Category:Category,

	pub Key:String,

	/// Content digest of the member when known; empty for key-only rows.
	pub Digest:String,
}

/// One compared member change.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChangeRow {
	pub Category:Category,

	/// Stable address of the member in the newer snapshot (or old key when
	/// removed).
	pub Key:String,

	pub Change:Change,

	/// Old key for `Renamed`/`Changed`/`Unchanged`/`Removed`; empty for `Added`.
	pub OldKey:String,

	/// New key for `Renamed`/`Changed`/`Unchanged`/`Added`; empty for `Removed`.
	pub NewKey:String,
}

/// Typed compatibility decision for one change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
	Supported,

	Fallback { Fallback:String },

	Unsupported { Reason:String },
}

/// One change with its typed compatibility decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayRow {
	pub Change:ChangeRow,

	pub Decision:Decision,
}

/// One fact-derived upstream snapshot identity and member set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	pub Root:String,

	pub Version:String,

	pub Commit:String,

	pub Digest:String,

	pub Members:Vec<Member>,
}

/// Typed compatibility overlay between two upstream snapshots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlay {
	pub OldVersion:String,

	pub NewVersion:String,

	pub OldDigest:String,

	pub NewDigest:String,

	pub Rows:Vec<OverlayRow>,
}

fn Member_Key(Category:Category, Key:&str) -> String {
	format!("{}|{}", Category.Key(), Key)
}

/// Diff two fact-derived member sets; `Renames` maps `(Category key, old key,
/// new key)`.
pub fn Diff(
	Old:&[Member],

	New:&[Member],

	Renames:&[(&str, &str, &str)],
) -> Vec<ChangeRow> {
	let mut Old_Map:BBTreeMap<String, &Member> = BBTreeMap::new();

	for Each in Old {
		Old_Map.insert(Member_Key(Each.Category, &Each.Key), Each);
	}

	let mut New_Map:BBTreeMap<String, &Member> = BBTreeMap::new();

	for Each in New {
		New_Map.insert(Member_Key(Each.Category, &Each.Key), Each);
	}

	let mut Rows:Vec<ChangeRow> = Vec::new();

	let mut Consumed:BBTreeSet<String> = BBTreeSet::new();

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
				Category:Old_Member.Category,

				Key:Old_Member.Key.clone(),

				Change,

				OldKey:Old_Member.Key.clone(),

				NewKey:New_Member.Key.clone(),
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
					Category:Old_Member.Category,

					Key:(*To).to_string(),

					Change:Change::Renamed,

					OldKey:Old_Member.Key.clone(),

					NewKey:(*To).to_string(),
				});

				continue;
			}
		}

		Rows.push(ChangeRow {
			Category:Old_Member.Category,

			Key:Old_Member.Key.clone(),

			Change:Change::Removed,

			OldKey:Old_Member.Key.clone(),

			NewKey:String::new(),
		});
	}

	for (Map_Key, New_Member) in &New_Map {
		if Old_Map.contains_key(Map_Key) || Consumed.contains(Map_Key) {
			continue;
		}

		Rows.push(ChangeRow {
			Category:New_Member.Category,

			Key:New_Member.Key.clone(),

			Change:Change::Added,

			OldKey:String::new(),

			NewKey:New_Member.Key.clone(),
		});
	}

	Rows.sort();

	Rows
}

/// Evaluate one change against the fallback map `(Category key, member key,
/// fallback)`.
pub fn Evaluate(
	Change:&ChangeRow,

	Fallbacks:&[(&str, &str, &str)],
) -> Decision {
	match Change.Change {
		Change::Unchanged | Change::Added | Change::Renamed => Decision::Supported,

		Change::Removed | Change::Changed => {
			let Found = Fallbacks.iter().find(|(Category, Key, _)| {
				*Category == Change.Category.Key()
					&& (*Key == Change.Key.as_str()
						|| *Key == Change.OldKey.as_str())
			});

			match Found {
				Some((_, _, Fallback)) if !Fallback.trim().is_empty() => {
					Decision::Fallback { Fallback:(*Fallback).to_string() }
				},

				_ => Decision::Unsupported {
					Reason:format!(
						"{} {} changed ({}) with no compatibility fallback",
						Change.Category.Key(),
						Change.Key,
						Change.Change.Key()
					),
				},
			}
		},
	}
}

/// Evaluate one fact-derived configuration setting symbol against the active
/// model: a present key is `Supported`; an absent key is classified as a
/// removed `contribution` member so declared fallbacks apply and an unfallbacked
/// absence is `Unsupported` instead of failing the fact or artifact stage.
pub fn Evaluate_Setting(
	Symbol:&str,

	Present_Key:Option<&str>,

	Renames:&[(&str, &str, &str)],

	Fallbacks:&[(&str, &str, &str)],
) -> Decision {
	if Present_Key.is_some() {
		return Decision::Supported;
	}

	let Change = ChangeRow {
		Category:Category::Contribution,

		Key:Symbol.to_string(),

		Change:Change::Removed,

		OldKey:Symbol.to_string(),

		NewKey:String::new(),
	};

	let Renamed_To = Renames.iter().find(|(Kind, From, _)| {
		*Kind == Category::Contribution.Key() && *From == Symbol
	});

	match Renamed_To {
		Some((_, _, To)) => {
			let Renamed = ChangeRow {
				Category:Category::Contribution,

				Key:(*To).to_string(),

				Change:Change::Renamed,

				OldKey:Symbol.to_string(),

				NewKey:(*To).to_string(),
			};

			Evaluate(&Renamed, Fallbacks)
		},

		None => Evaluate(&Change, Fallbacks),
	}
}

/// Compare two fact-derived snapshots and gate every change.
pub fn Compare(
	Old:&Snapshot,

	New:&Snapshot,

	Renames:&[(&str, &str, &str)],

	Fallbacks:&[(&str, &str, &str)],
) -> Overlay {
	let Rows:Vec<OverlayRow> = Diff(&Old.Members, &New.Members, Renames)
		.into_iter()
		.map(|Change| {
			let Decision = Evaluate(&Change, Fallbacks);

			OverlayRow { Change, Decision }
		})
		.collect();

	Overlay {
		OldVersion:Old.Version.clone(),

		NewVersion:New.Version.clone(),

		OldDigest:Old.Digest.clone(),

		NewDigest:New.Digest.clone(),

		Rows,
	}
}

/// One typed universal-graph node row for the upstream contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpstreamFact {
	Identity(super::Identity::Upstream),

	Change(OverlayRow),
}

/// The universal contract-graph node kind for upstream identity/compatibility rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpstreamNode;

impl Kind for UpstreamNode {
	type Row = UpstreamFact;

	const Kind:NodeKind::Enum = NodeKind::Enum::Provenance;
}

impl Common::Surface::Schema::Schema for UpstreamNode {
	type Policy = Common::Surface::Schema::Policy::Struct;

	type Provenance = Common::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "UpstreamCompatibility";

	fn Columns() -> &'static [&'static str] {
		&["Category", "Key", "Change", "OldKey", "NewKey", "Decision"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		match Row {
			UpstreamFact::Identity(Identity) => {
				if Identity.Root.trim().is_empty() {
					Err(String::from("upstream identity node has an empty root"))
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

/// One `Instance<UpstreamNode>` compatibility/identity row (the single generic primitive).
pub type Upstream_Instance = Common::Surface::Schema::Instance<UpstreamNode>;

/// Wrap the old/new identities and every overlay row as `Instance<UpstreamNode>` values.
pub fn Upstream_Instances(
	Old:&Snapshot,

	New:&Snapshot,

	Overlay:&Overlay,
) -> Vec<Upstream_Instance> {
	let Provenance = Common::Surface::Schema::Provenance::Struct {
		Generator:String::from("Rest.Fact.Upstream.Compatibility"),

		Upstream_Version:New.Version.clone(),

		Upstream_Digest:New.Digest.clone(),

		Certificate:String::new(),
	};

	let mut Out:Vec<Upstream_Instance> = vec![
		Common::Surface::Schema::Instance::With_Policy(
			Identity_ID(Old, "old"),
			UpstreamFact::Identity(super::Identity::Upstream {
				Root:Old.Root.clone(),
				Version:Old.Version.clone(),
				Commit:Old.Commit.clone(),
				Digest:Old.Digest.clone(),
			}),
			Common::Surface::Schema::Policy::Struct::default(),
			Provenance.clone(),
		),
		Common::Surface::Schema::Instance::With_Policy(
			Identity_ID(New, "new"),
			UpstreamFact::Identity(super::Identity::Upstream {
				Root:New.Root.clone(),
				Version:New.Version.clone(),
				Commit:New.Commit.clone(),
				Digest:New.Digest.clone(),
			}),
			Common::Surface::Schema::Policy::Struct::default(),
			Provenance.clone(),
		),
	];

	for Row in &Overlay.Rows {
		Out.push(Common::Surface::Schema::Instance::With_Policy(
			Change_ID(&Row.Change),
			UpstreamFact::Change(Row.clone()),
			Common::Surface::Schema::Policy::Struct::default(),
			Provenance.clone(),
		));
	}

	Out
}

/// Stable node identity of one snapshot identity node.
pub fn Identity_ID(Snapshot:&Snapshot, Label:&str) -> String {
	let Anchor = if Snapshot.Version.trim().is_empty() {
		Snapshot.Digest.as_str()
	} else {
		Snapshot.Version.as_str()
	};

	format!("Upstream/{Label}@{Anchor}")
}

/// One identity node carrying the resolved upstream identity.
pub fn Identity_Node(Snapshot:&Snapshot, Label:&str) -> Node<UpstreamNode> {
	Node::New(
		Identity_ID(Snapshot, Label),
		UpstreamFact::Identity(super::Identity::Upstream {
			Root:Snapshot.Root.clone(),

			Version:Snapshot.Version.clone(),

			Commit:Snapshot.Commit.clone(),

			Digest:Snapshot.Digest.clone(),
		}),
	)
}

/// Stable node identity of one overlay change row.
pub fn Change_ID(Change:&ChangeRow) -> String {
	format!(
		"UpstreamChange/{}:{}:{}",
		Change.Category.Key(),
		Change.Key,
		Change.Change.Key()
	)
}

/// One change node carrying its typed overlay row and decision.
pub fn Change_Node(Row:&OverlayRow) -> Node<UpstreamNode> {
	Node::New(Change_ID(&Row.Change), UpstreamFact::Change(Row.clone()))
}

/// Decision label used on guard edges.
pub fn Decision_Label(Decision:&Decision) -> String {
	match Decision {
		Decision::Supported => String::from("Supported"),

		Decision::Fallback { Fallback } => format!("Fallback:{Fallback}"),

		Decision::Unsupported { Reason } => format!("Unsupported:{Reason}"),
	}
}

/// Identity graph: old and new upstream version nodes with one `Versions` edge.
pub fn Identity_Graph(
	Old:&Snapshot,

	New:&Snapshot,
) -> Graph<UpstreamNode, Versions> {
	let Old_Node = Identity_Node(Old, "old");

	let New_Node = Identity_Node(New, "new");

	let Edge = Edge::New(
		Old_Node.NoticeId.clone(),
		New_Node.NoticeId.clone(),
		format!("{} -> {}", Old.Version, New.Version),
	);

	Graph { Nodes:vec![Old_Node, New_Node], Edges:vec![Edge] }
}

/// Overlay graph: the new upstream identity node plus one change node per row,
/// each guarded by a `Guards` edge labelled with its typed decision.
pub fn Overlay_Graph(
	New:&Snapshot,

	Overlay:&Overlay,
) -> Graph<UpstreamNode, Guards> {
	let Identity = Identity_Node(New, "new");

	let mut Nodes:Vec<Node<UpstreamNode>> = vec![Identity.clone()];

	let mut Edges:Vec<Edge<Guards>> = Vec::new();

	for Row in &Overlay.Rows {
		let Node = Change_Node(Row);

		Edges.push(Edge::New(
			Node.NoticeId.clone(),
			Identity.NoticeId.clone(),
			Decision_Label(&Row.Decision),
		));

		Nodes.push(Node);
	}

	Graph { Nodes, Edges }
}

/// Validate and measure the overlay through the universal contract graph evaluator.
pub fn Evaluate_Overlay(
	New:&Snapshot,

	Overlay:&Overlay,
) -> Result<Common::Surface::Graph::Evaluation, String> {
	let Graph = Overlay_Graph(New, Overlay);

	Common::Surface::Graph::Evaluate(&Graph, |Node| match &Node.Body {
		UpstreamFact::Identity(Identity) => {
			if Identity.Root.trim().is_empty() {
				Err(String::from("upstream identity node has an empty root"))
			} else {
				Ok(())
			}
		},

		UpstreamFact::Change(Row) => {
			if Row.Change.Key.trim().is_empty() {
				Err(String::from("upstream change node has an empty key"))
			} else {
				Ok(())
			}
		},
	})
}

/// Build a member snapshot from one stored fact snapshot manifest identity.
pub fn Snapshot_From_Manifest(
	Manifest:&Hosted::FactSnapshot::Manifest,

	Members:Vec<Member>,
) -> Snapshot {
	Snapshot {
		Root:Manifest.Upstream.Root.clone(),

		Version:Manifest.Upstream.Version.clone(),

		Commit:Manifest.Upstream.Commit.clone(),

		Digest:Manifest.Upstream.Digest.clone(),

		Members,
	}
}

/// Compare two stored fact snapshot manifests (active vs archived version) with
/// their fact-derived members.
pub fn Compare_Manifests(
	Old:&Hosted::FactSnapshot::Manifest,

	Old_Members:Vec<Member>,

	New:&Hosted::FactSnapshot::Manifest,

	New_Members:Vec<Member>,

	Renames:&[(&str, &str, &str)],

	Fallbacks:&[(&str, &str, &str)],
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
	use super::{
		Category,
		Change,
		Compare,
		Decision,
		Diff,
		Evaluate,
		Evaluate_Setting,
		Member,
		Snapshot,
	};

	fn Member_Of(Category:Category, Key:&str, Digest:&str) -> Member {
		Member { Category, Key:Key.to_string(), Digest:Digest.to_string() }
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

		let Find = |Category:Category, Key:&str| {
			Rows.iter()
				.find(|Each| Each.Category == Category && Each.Key == Key)
				.map(|Each| Each.Change)
		};

		assert_eq!(Find(Category::ProtocolMethod, "mainThreadKeep"), Some(Change::Unchanged));

		assert_eq!(Find(Category::ProtocolMethod, "mainThreadRenamed"), Some(Change::Renamed));

		assert_eq!(Find(Category::ProtocolMethod, "mainThreadDropMe"), Some(Change::Removed));

		assert_eq!(Find(Category::Service, "changedService"), Some(Change::Changed));

		assert_eq!(Find(Category::Channel, "newChannel"), Some(Change::Added));

		assert_eq!(Diff(&Old, &New, &[("protocol-method", "mainThreadRenameMe", "mainThreadRenamed")]), Rows);
	}

	#[test]
	fn gate_supports_added_renamed_and_falls_back_or_refuses_removed_changed() {
		let Old = vec![Member_Of(Category::Service, "removedService", "a")];

		let New = vec![Member_Of(Category::Channel, "addedChannel", "b")];

		let Rows = Diff(&Old, &New, &[]);

		let Removed = Rows.iter().find(|Each| Each.Change == Change::Removed).expect("removed row");

		let Added = Rows.iter().find(|Each| Each.Change == Change::Added).expect("added row");

		assert_eq!(Evaluate(Added, &[]), Decision::Supported);

		assert!(matches!(Evaluate(Removed, &[]), Decision::Unsupported { .. }));

		assert_eq!(
			Evaluate(Removed, &[("service", "removedService", "stockFallback")]),
			Decision::Fallback { Fallback:String::from("stockFallback") }
		);

		let Overlay = Compare(
			&Snapshot {
				Root:String::from("Upstream"),

				Version:String::from("1.80.0"),

				Commit:String::new(),

				Digest:String::from("old"),

				Members:Old,
			},
			&Snapshot {
				Root:String::from("Upstream"),

				Version:String::from("1.152.0"),

				Commit:String::new(),

				Digest:String::from("new"),

				Members:New,
			},
			&[],
			&[("service", "removedService", "stockFallback")],
		);

		assert_eq!(Overlay.OldVersion, "1.80.0");

		assert_eq!(Overlay.NewVersion, "1.152.0");

		assert_eq!(Overlay.Rows.len(), 2);
	}

	#[test]
	fn overlay_projects_into_universal_contract_graph() {
		let Old = Snapshot {
			Root:String::from("Upstream"),

			Version:String::from("1.80.0"),

			Commit:String::new(),

			Digest:String::from("old"),

			Members:vec![Member_Of(Category::Service, "removedService", "a")],
		};

		let New = Snapshot {
			Root:String::from("Upstream"),

			Version:String::from("1.152.0"),

			Commit:String::new(),

			Digest:String::from("new"),

			Members:vec![Member_Of(Category::Channel, "addedChannel", "b")],
		};

		let Overlay = Compare(
			&Old,
			&New,
			&[],
			&[("service", "removedService", "stockFallback")],
		);

		let Identities = Identity_Graph(&Old, &New);

		assert_eq!(Identities.Nodes.len(), 2);

		assert_eq!(Identities.Edges.len(), 1);

		assert!(Identities.Validate().is_ok());

		let Measured = Evaluate_Overlay(&New, &Overlay).expect("overlay graph evaluates");

		assert_eq!(Measured.Nodes, 1 + Overlay.Rows.len());

		assert_eq!(Measured.Edges, Overlay.Rows.len());

		assert_eq!(
			Measured.By_Relation.get("Guards"),
			Some(&Overlay.Rows.len())
		);
	}

	#[test]
	fn setting_symbol_presence_uses_typed_compatibility_decisions() {
		assert_eq!(
			Evaluate_Setting("ChatAIDisabledSettingId", Some("chat.disableAIFeatures"), &[], &[]),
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
			Decision::Fallback { Fallback:String::from("skip") }
		);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Common::Surface::Graph::{
	Edge,
	Graph,
	Guards,
	Kind,
	Node,
	NodeKind,
	Versions,
};
