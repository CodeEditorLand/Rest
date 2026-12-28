//! # Fact::Scan::Merge: the per-file results folded into one outcome
//!
//! ## Contract
//!
//! - `Fn(<Parts>, <Kinds>) -> Outcome::Struct`: folds per-file results into the
//!   pass outcome in walk order, concatenates each family, sums coverage, keys
//!   each family (`Operational::Reduce::By_Key::Fn`) and aggregates mined
//!   motifs.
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
//!
//! Because: the parallel collect finishes in any order; the fold is the one
//! place order is restored and derived values (dependents, keys, motif counts)
//! are computed.

/// Fold the per-file results into the pass's outcome.
pub fn Fn(
	Parts:Vec<Partial::Struct>,

	Kinds:&[Store::Knowledge::FactKind::Type],
) -> Outcome::Struct {

	let mut Services:Vec<Store::Contract::Service::Type> = Vec::new();

	let mut Channels:Vec<Store::Contract::Channel::Type> = Vec::new();

	let mut Schemas:Vec<Store::Contract::Schema::Type> = Vec::new();

	let mut Proxies:Vec<Store::Contract::Proxy::Type> = Vec::new();

	let mut Conditions:Vec<Store::Contract::Condition::Type> = Vec::new();

	let mut Commands:Vec<Store::Contract::Command::Type> = Vec::new();

	let mut Keybindings:Vec<Store::Inventory::Keybinding::Type> = Vec::new();

	let mut ExtensionPoints:Vec<Store::Interface::ExtensionPoint::Type> =
		Vec::new();

	let mut Menus:Vec<Store::Inventory::Menu::Type> = Vec::new();

	let mut StateFamilies:Vec<Store::Lifecycle::StateFamily::Type> = Vec::new();

	let mut Events:Vec<Store::Lifecycle::Event::Type> = Vec::new();

	let mut Surfaces:Vec<Store::Inventory::Surface::Type> = Vec::new();

	let mut PromptLocations:Vec<Common::Agent::Directory::Type::Row::Struct> =
		Vec::new();

	let mut Constants:Vec<crate::Fact::Upstream::Constants::Row::Struct> =
		Vec::new();

	let mut References:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	let mut Mined_Counts:BBTreeMap<String, (u64, BBTreeSet<String>, String)> =
		BBTreeMap::new();

	let mut Matched:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Each in Parts {
		for (ID, Count) in Each.Matched {
			*Matched.entry(ID).or_insert(0) += Count;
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
			let Entry = Mined_Counts.entry(Hit.Motif).or_insert_with(|| {
				(0, BBTreeSet::new(), format!("{}:{}", Each.Module, Hit.Line))
			});

			Entry.0 += 1;

			Entry.1.insert(Each.Module.clone());
		}

		for (Name, Relative) in Each.References {
			References.entry(Name).or_default().insert(Relative);
		}

		Scanned += Each.Scanned;

		Skipped += Each.Skipped;
	}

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

	let mut Mined:Vec<Store::Knowledge::Mined::Type> = Mined_Counts
		.into_iter()
		.map(|(Motif, (Count, Modules, Sample))| {
			let Claimed = Kinds.iter().any(|Each| {
				Each.Callee.split(',').any(|Name| Name.trim() == Motif.as_str())
			});

			Store::Knowledge::Mined::Type {
				Claimed,

				Count,

				Modules:Modules.len() as u64,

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

	let ReferenceMap:std::collections::HashMap<
		String,

		std::collections::HashSet<String>,

	> = References
		.iter()
		.map(|(Name, Files)| (Name.clone(), Files.iter().cloned().collect()))
		.collect();

	let Consumers =
		Store::Projection::Consumer::Derive::Fn(&Services, &ReferenceMap);

	Outcome::Struct {
		Channels,

		Commands,

		Constants,

		Conditions,

		Consumers,

		Events,

		ExtensionPoints,

		Keybindings,

		Matched:Matched.into_iter().collect(),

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

		Stats:Hosted::FactScan::Stats::Struct::default(),
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{Outcome, Partial};
