//! # Fact::Scan::Merge: the per-file results folded into one outcome
//!
//! ## Contract
//!
//! - `Fn(<Parts>, <Kinds>) -> Outcome::ScanOutcomeRow`: folds per-file results
//!   into the pass outcome in walk order, concatenates each family, sums
//!   coverage, keys each family (`Operational::Reduce::By_Key::Fn`) and
//!   aggregates mined motifs.
//! - `MUST` sum per-kind hit counts, union each name's reference file set and
//!   keep the first mined-motif location in walk order through
//!   `Hosted::Remap::GroupByKey::Fn` with `CollisionPolicy::Reduce` and
//!   `FoldOrder::SourceOrder` over `(key, walk index)` source keys (mechanism:
//!   `FoldByKey`).
//! - `MUST` compute every service's `Dependents` from the collected references
//!   (mechanism: `Operational::Reduce::Referrers::Fn`).
//! - `MUST` mark a mined motif `Claimed` when a declared `FactKind` callee list
//!   names it (mechanism: comma-split callee match).
//! - `MUST` sort mined motifs by count descending then motif ascending
//!   (mechanism: `sort_by`).
//! - Refuses an order that depends on completion time: `Parts` is folded
//!   sequentially in walk order (mechanism: ordered fold).
//!
//! ## Limits
//!
//! - Does not drop a rare motif: every motif is kept; the review frontier ranks
//!   by declaration shape, not here.
//! - Does not deduplicate `Parts`; the caller supplies them in walk order.
//! - Record-list ordering and dedup stay with
//!   `Operational::Reduce::By_Key::Fn`; this file owns only the keyed
//!   accumulations through `Hosted::Remap`.
//!
//! Because: the parallel collect finishes in any order; the fold is the one
//! place order is restored and derived values (dependents, keys, motif counts)
//! are computed.

/// Fold the per-file results into the pass's outcome.
pub fn Fn(
	Parts: Vec<Partial::ScanPartial>,

	Kinds: &[Store::Knowledge::FactKind::Type],
) -> Outcome::ScanOutcomeRow {
	let mut Services: Vec<Store::Contract::Service::Type> = Vec::new();

	let mut Channels: Vec<Store::Contract::Channel::Type> = Vec::new();

	let mut Schemas: Vec<Store::Contract::Schema::Type> = Vec::new();

	let mut Proxies: Vec<Store::Contract::Proxy::Type> = Vec::new();

	let mut Conditions: Vec<Store::Contract::Condition::Type> = Vec::new();

	let mut Commands: Vec<Store::Contract::Command::Type> = Vec::new();

	let mut Keybindings: Vec<Store::Inventory::Keybinding::Type> = Vec::new();

	let mut ExtensionPoints: Vec<Store::Interface::ExtensionPoint::Type> =
		Vec::new();

	let mut Menus: Vec<Store::Inventory::Menu::Type> = Vec::new();

	let mut StateFamilies: Vec<Store::Lifecycle::StateFamily::Type> =
		Vec::new();

	let mut Events: Vec<Store::Lifecycle::Event::Type> = Vec::new();

	let mut Surfaces: Vec<Store::Inventory::Surface::Type> = Vec::new();

	let mut PromptLocations: Vec<
		Common::Agent::Directory::Type::Row::TypeRowRow,
	> = Vec::new();

	let mut Constants: Vec<
		crate::Fact::Upstream::Constants::Row::ConstantsRowRow,
	> = Vec::new();

	let mut Reference_Entries: Vec<(String, BBTreeSet<String>)> = Vec::new();

	let mut Mined_Entries: Vec<(String, (u64, BBTreeSet<String>, String))> =
		Vec::new();

	let mut Matched_Entries: Vec<(String, usize)> = Vec::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Each in Parts {
		for (ID, Count) in Each.Matched {
			Matched_Entries.push((ID, Count));
		}

		Services.extend(Each.Services);

		Channels.extend(Each.Channels);

		Schemas.extend(Each.Schemas);

		Proxies.extend(Each.Proxies);

		Conditions.extend(Each.Conditions);

		Commands.extend(Each.Commands);

		Keybindings.extend(Each.Keybindings);

		ExtensionPoints.extend(Each.ExtensionPoints);

		Menus.extend(Each.Menus);

		StateFamilies.extend(Each.StateFamilies);

		Events.extend(Each.Events);

		Surfaces.extend(Each.Surfaces);

		PromptLocations.extend(Each.PromptLocations);

		Constants.extend(Each.Constants);

		for Hit in Each.Mined {
			let mut Modules = BBTreeSet::new();

			Modules.insert(Each.Module.clone());

			Mined_Entries.push((
				Hit.Motif,
				(1u64, Modules, format!("{}:{}", Each.Module, Hit.Line)),
			));
		}

		for (Name, Relative) in Each.References {
			let mut Modules = BBTreeSet::new();

			Modules.insert(Relative);

			Reference_Entries.push((Name, Modules));
		}

		Scanned += Each.Scanned;

		Skipped += Each.Skipped;
	}

	let Matched = FoldByKey(Matched_Entries, SumCount);

	let References = FoldByKey(Reference_Entries, UnionSet);

	let Mined_Counts = FoldByKey(Mined_Entries, AccumulateMined);

	for One in &mut Services {
		One.Dependents = Operational::Reduce::Referrers::Fn(
			References.get(One.Symbol.as_str()).into_iter().flatten(),
			&One.Module,
		);
	}

	let Services = Operational::Reduce::By_Key::Fn(Services, |A| {
		(A.ID.clone(), A.Module.clone())
	});

	let Channels = Operational::Reduce::By_Key::Fn(Channels, |A| {
		(A.ID.clone(), A.Module.clone())
	});

	let Schemas = Operational::Reduce::By_Key::Fn(Schemas, |A| A.ID.clone());

	let Proxies = Operational::Reduce::By_Key::Fn(Proxies, |A| {
		(A.ID.clone(), A.Module.clone())
	});

	let Conditions = Operational::Reduce::By_Key::Fn(Conditions, |A| A.Key());

	let Commands = Operational::Reduce::By_Key::Fn(Commands, |A| {
		(A.ID.clone(), A.Module.clone())
	});

	let Keybindings = Operational::Reduce::By_Key::Fn(Keybindings, |A| A.Key());

	let ExtensionPoints =
		Operational::Reduce::By_Key::Fn(ExtensionPoints, |A| A.Key());

	let Menus = Operational::Reduce::By_Key::Fn(Menus, |A| A.Key());

	let StateFamilies =
		Operational::Reduce::By_Key::Fn(StateFamilies, |A| A.Key());

	let Events = Operational::Reduce::By_Key::Fn(Events, |A| A.Key());

	let Surfaces = Operational::Reduce::By_Key::Fn(Surfaces, |A| A.ID.clone());

	let mut Mined: Vec<Store::Knowledge::Mined::Type> = Mined_Counts
		.into_iter()
		.map(|(Motif, (Count, Modules, Sample))| {
			let Claimed = Kinds.iter().any(|Each| {
				Each.Callee.split(',').any(|Name| Name.trim() == Motif.as_str())
			});

			Store::Knowledge::Mined::Type {
				Claimed,

				Count,

				Modules: Modules.len() as u64,

				Motif,

				Sample,
			}
		})
		.collect();

	// Every motif is kept: the store is the catalogue of the whole source, not
	// a top-200 sample. The review frontier ranks by declaration shape.
	Mined.sort_by(|A, B| {
		B.Count.cmp(&A.Count).then_with(|| A.Motif.cmp(&B.Motif))
	});

	let ReferenceMap: BBTreeMap<String, BBTreeSet<String>> = References
		.iter()
		.map(|(Name, Files)| (Name.clone(), Files.iter().cloned().collect()))
		.collect();

	let Consumers =
		Store::Projection::Consumer::Derive::Fn(&Services, &ReferenceMap);

	Outcome::ScanOutcomeRow {
		Channels,

		Commands,

		Constants,

		Conditions,

		Consumers,

		Events,

		ExtensionPoints,

		Keybindings,

		Matched: Matched.into_iter().collect(),

		Menus,

		Mined,

		Proxies,

		PromptLocations,

		Scanned,

		Schemas,

		Services,

		Skipped,

		StateFamilies,

		Surfaces,

		Stats: Hosted::FactScan::Stats::FactScanStatsRow::default(),
	}
}

/// Groups `(key, value)` pairs by key and folds each group in walk order.
///
/// The source key is `(key, walk index)` and the destination is `key`, so
/// `Hosted::Remap::SortGroup` orders each group by the original index and
/// `FoldOrder::SourceOrder` folds it left in that order.
fn FoldByKey<K, V, C>(Pairs: Vec<(K, V)>, Combine: C) -> BBTreeMap<K, V>
where
	K: Clone + Eq + Ord + std::hash::Hash + std::fmt::Debug + Send + Sync,
	C: Combine<Value = V>, {
	let Entries: Vec<Entry<(K, usize), V>> = Pairs
		.into_iter()
		.enumerate()
		.map(|(Index, (Key, Value))| Entry::New((Key, Index), Value))
		.collect();

	let Plan = MapKey::<(K, usize), K, _>::New(
		|(Key, _Index): &(K, usize)| -> Result<K, ProjectError> {
			Ok((*Key).clone())
		},
	);

	GroupByKey::Fn(
		Entries,
		&Plan,
		CollisionPolicy::Reduce { Combine, Order: FoldOrder::SourceOrder },
	)
	.expect("the merge key projection is total")
}

/// Sums per-kind hit counts.
struct SumCount;

impl Combine for SumCount {
	type Value = usize;

	fn Combine(&self, Left: usize, Right: usize) -> usize { Left + Right }
}

/// Unions reference file sets.
struct UnionSet;

impl Combine for UnionSet {
	type Value = BBTreeSet<String>;

	fn Combine(
		&self,

		mut Left: BBTreeSet<String>,

		Right: BBTreeSet<String>,
	) -> BBTreeSet<String> {
		Left.extend(Right);

		Left
	}
}

/// Sums mined-motif counts, unions their modules and keeps the first location.
struct AccumulateMined;

impl Combine for AccumulateMined {
	type Value = (u64, BBTreeSet<String>, String);

	fn Combine(
		&self,

		mut Left: (u64, BBTreeSet<String>, String),

		Right: (u64, BBTreeSet<String>, String),
	) -> (u64, BBTreeSet<String>, String) {
		Left.0 += Right.0;

		Left.1.extend(Right.1);

		// `Left.2` is the earlier walk-order sample and stays.
		Left
	}
}

#[cfg(test)]
mod Tests {
	use crate::Fact::Analysis::Mine::Hit::MineHitRow as Hit;
	use super::*;

	#[test]
	fn FoldByKey_Sums_Counts_By_Key() {
		let Reduced = FoldByKey(
			vec![
				(String::from("b"), 2usize),
				(String::from("a"), 1usize),
				(String::from("b"), 3usize),
			],
			SumCount,
		);

		assert_eq!(
			Reduced.into_iter().collect::<Vec<_>>(),
			vec![(String::from("a"), 1), (String::from("b"), 5)]
		);
	}

	#[test]
	fn FoldByKey_Unions_Reference_Sets() {
		let Entry = |Module: &str| {
			let mut Modules = BBTreeSet::new();

			Modules.insert(String::from(Module));

			Modules
		};

		let Reduced = FoldByKey(
			vec![
				(String::from("ITerminalService"), Entry("vs/a.ts")),
				(String::from("ITerminalService"), Entry("vs/b.ts")),
				(String::from("ITerminalService"), Entry("vs/a.ts")),
			],
			UnionSet,
		);

		let Modules = Reduced.get("ITerminalService").expect("reference set");

		assert_eq!(Modules.len(), 2);

		assert!(Modules.iter().any(|Each| Each.as_str() == "vs/a.ts"));

		assert!(Modules.iter().any(|Each| Each.as_str() == "vs/b.ts"));
	}

	#[test]
	fn FoldByKey_Accumulates_Mined_And_Keeps_First_Location() {
		let Entry = |Module: &str, Sample: &str| {
			let mut Modules = BBTreeSet::new();

			Modules.insert(String::from(Module));

			(1u64, Modules, String::from(Sample))
		};

		let Reduced = FoldByKey(
			vec![
				(String::from("motif"), Entry("vs/a.ts", "vs/a.ts:10")),
				(String::from("motif"), Entry("vs/b.ts", "vs/b.ts:20")),
				(String::from("motif"), Entry("vs/a.ts", "vs/a.ts:30")),
			],
			AccumulateMined,
		);

		let (Count, Modules, Sample) =
			Reduced.get("motif").expect("motif group");

		assert_eq!(*Count, 3);

		assert_eq!(Modules.len(), 2);

		assert!(Modules.iter().any(|Each| Each.as_str() == "vs/a.ts"));

		assert!(Modules.iter().any(|Each| Each.as_str() == "vs/b.ts"));

		assert_eq!(Sample.as_str(), "vs/a.ts:10");
	}

	#[test]
	fn Merge_Preserves_Walk_Order_Counts_And_First_Location() {
		let mut First = Partial::ScanPartial::default();

		First.Module = String::from("vs/a.ts");

		First.Scanned = 1;

		First.Matched.insert(String::from("fact.command"), 2);

		First.Matched.insert(String::from("fact.menu"), 1);

		First.Mined.push(Hit {
			Motif: String::from("registerCommand"),

			Line: 10,
		});

		First.Mined.push(Hit {
			Motif: String::from("registerChannel"),

			Line: 12,
		});

		let mut Second = Partial::ScanPartial::default();

		Second.Module = String::from("vs/b.ts");

		Second.Skipped = 1;

		Second.Matched.insert(String::from("fact.command"), 3);

		Second.Mined.push(Hit {
			Motif: String::from("registerCommand"),

			Line: 40,
		});

		let Merged = super::Fn(vec![First, Second], &[]);

		assert_eq!(Merged.Scanned, 1);

		assert_eq!(Merged.Skipped, 1);

		assert_eq!(
			Merged.Matched,
			vec![
				(String::from("fact.command"), 5),
				(String::from("fact.menu"), 1)
			]
		);

		assert_eq!(Merged.Mined.len(), 2);

		assert_eq!(Merged.Mined[0].Motif, "registerCommand");

		assert_eq!(Merged.Mined[0].Count, 2);

		assert_eq!(Merged.Mined[0].Modules, 2);

		assert_eq!(Merged.Mined[0].Sample, "vs/a.ts:10");

		assert_eq!(Merged.Mined[1].Motif, "registerChannel");

		assert_eq!(Merged.Mined[1].Count, 1);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::Remap::{
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	Entry::Entry,
	FoldOrder::FoldOrder,
	GroupByKey,
	MapKey::MapKey,
	ProjectError::ProjectError,
};

use super::{Outcome, Partial};
