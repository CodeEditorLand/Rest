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
	pub Version:String,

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

#[cfg(test)]
mod Test {
	use super::{
		Category,
		Change,
		Compare,
		Decision,
		Diff,
		Evaluate,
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
				Version:String::from("1.80.0"),

				Digest:String::from("old"),

				Members:Old,
			},
			&Snapshot {
				Version:String::from("1.152.0"),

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
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
