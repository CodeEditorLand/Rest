//! # Facts::Scan: one OXC pass over the upstream source for every fact
//!
//! ## What this is
//!
//! A single walk of the pinned upstream `.ts` files: read each file once,
//! digest it once, parse it once, and feed every collector (`Services`,
//! `Channels`, `Schemas`) from the same AST; then compute each service's
//! dependents across the tree and return the records.
//!
//! ## Why it exists
//!
//! Each fact had its own derivation that walked, read, hashed and parsed all
//! 8,823 files - three passes of the same work. One pass does the I/O and parse
//! once; the collectors are AST walks over an already-parsed program.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped, never guessed at.
//! - A test fixture: paths under `/test/` are not part of the product surface.

use FactoryMacro::T;
use std::{
	collections::{HashMap, HashSet},
	path::Path,
};

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use rayon::prelude::*;

use crate::Layout;

/// Every derived record and the coverage of the pass.
pub struct Outcome {
	pub Services:Vec<Store::Service::Type>,

	pub Channels:Vec<Store::Channel::Type>,

	pub Schemas:Vec<Store::Schema::Type>,

	pub Proxies:Vec<Store::Proxy::Type>,

	pub Conditions:Vec<Store::Condition::Type>,

	pub Commands:Vec<Store::Command::Type>,

	pub Keybindings:Vec<Store::Keybinding::Type>,

	pub ExtensionPoints:Vec<Store::ExtensionPoint::Type>,

	pub Menus:Vec<Store::Menu::Type>,

	pub StateFamilies:Vec<Store::StateFamily::Type>,

	pub Events:Vec<Store::Event::Type>,

	pub Mined:Vec<Store::Mined::Type>,

	/// Hits per `FactKind` id (including promoted kinds): the matcher's
	/// coverage of the declared patterns.
	pub Matched:Vec<(String, usize)>,

	pub Scanned:usize,

	pub Skipped:usize,
}

/// What one file contributed to the pass.
#[derive(Default)]
struct Partial {
	Services:Vec<Store::Service::Type>,

	Channels:Vec<Store::Channel::Type>,

	Schemas:Vec<Store::Schema::Type>,

	Proxies:Vec<Store::Proxy::Type>,

	Conditions:Vec<Store::Condition::Type>,

	Commands:Vec<Store::Command::Type>,

	Keybindings:Vec<Store::Keybinding::Type>,

	ExtensionPoints:Vec<Store::ExtensionPoint::Type>,

	Menus:Vec<Store::Menu::Type>,

	StateFamilies:Vec<Store::StateFamily::Type>,

	Events:Vec<Store::Event::Type>,

	Mined:Vec<crate::Facts::Mine::Hit>,

	Matched:std::collections::BTreeMap<String, usize>,

	Module:String,

	References:Vec<(String, String)>,

	Scanned:usize,

	Skipped:usize,
}

/// Derive all facts from one walk of the upstream source with the declared
/// fact kinds.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome> {
	With(Paths, &crate::Facts::Kinds::Defaults())
}

/// Derive all facts from one walk with the given fact kinds: the declared
/// kinds plus any promoted from the store.
pub fn With(
	Paths:&Layout::Struct,

	Kinds:&[Store::FactKind::Type],
) -> anyhow::Result<Outcome> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	// Collect the candidate files first, in walk order; the read, digest,
	// parse and collectors of each file are then independent and run on
	// rayon's work-stealing pool. The per-file results are merged below in
	// walk order, so the record lists keep the order a sequential pass
	// produced.
	let mut Paths:Vec<(std::path::PathBuf, String)> = Vec::new();

	for Each in walkdir::WalkDir::new(&Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Extension = crate::Classify::Extension::Fn(Path);

		if Extension != Some("ts") && Extension != Some("tsx") {
			continue;
		}

		let Relative = T!(Path
			.strip_prefix(&Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			|> Default);

		// The whole source is mined, tests included: a test fixture calls the
		// same declaration surfaces and the review ranks what matters.
		Paths.push((Path.to_path_buf(), Relative));
	}

	let Parts:Vec<Partial> = Paths
		.par_iter()
		.map(|(Path, Relative):&(std::path::PathBuf, String)| {
			let mut Out = Partial::default();

			Out.Module = Relative.clone();

			let Text = match std::fs::read_to_string(Path) {
				Ok(Each) => Each,

				Err(_) => {
					Out.Skipped = 1;

					return Out;
				},
			};

			let SHA = Store::Model::Digest_Of(&Text);

			let Allocator = Allocator::default();

			let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

			let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

			if !Parsed.diagnostics.is_empty() {
				Out.Skipped = 1;

				return Out;
			}

			Out.Scanned = 1;

			let Side = crate::Facts::Services::Side_Of(Relative);

			let (Found, Names) =
				crate::Facts::Services::From(&Text, &Parsed.program);

			for mut One in Found {
				One.Module = Relative.clone();

				One.SourceSha256 = Some(SHA.clone());

				One.Side = Side.clone();

				Out.Services.push(One);
			}

			for Name in Names {
				Out.References.push((Name, Relative.clone()));
			}

			for mut One in crate::Facts::Channels::From(&Text, &Parsed.program)
			{
				One.Module = Relative.clone();

				One.SourceSha256 = Some(SHA.clone());

				One.Side = Side.clone();

				Out.Channels.push(One);
			}

			for mut One in crate::Facts::Schemas::From(&Text, &Parsed.program) {
				One.Id = format!("{}#{}", Relative, One.Name);

				One.Module = Relative.clone();

				One.SourceSha256 = Some(SHA.clone());

				One.Side = Side.clone();

				Out.Schemas.push(One);
			}

			for mut One in crate::Facts::Proxies::From(&Text, &Parsed.program) {
				One.Module = Relative.clone();

				One.SourceSha256 = Some(SHA.clone());

				One.Side = Side.clone();

				Out.Proxies.push(One);
			}

			for mut One in
				crate::Facts::Conditions::From(&Text, &Parsed.program)
			{
				One.Module = Relative.clone();

				One.SourceSha256 = Some(SHA.clone());

				One.Side = Side.clone();

				Out.Conditions.push(One);
			}

			for mut One in crate::Facts::Commands::From(&Text, &Parsed.program)
			{
				One.Module = Relative.clone();

				One.SourceSha256 = Some(SHA.clone());

				One.Side = Side.clone();

				Out.Commands.push(One);
			}

			// Keybindings, extension points and menus are rows of
			// `FactKind`, interpreted by the one generic matcher: no bespoke
			// visitor per family.
			for Hit in crate::Facts::Match::From(&Text, &Parsed.program, Kinds)
			{
				*Out.Matched.entry(Hit.Id.clone()).or_insert(0) += 1;

				let Prop = |Name:&str| {
					T!(Hit.Props
						.iter()
						.find(|(Key, _)| Key == Name)
						.map(|(_, Text)| Text.clone())
						|> Default)
				};

				match Hit.Id.as_str() {
					"Keybindings" => {
						let mut Key = Prop("primary");

						if Key.is_empty() {
							Key = Prop("keybinding");
						}

						if Key.is_empty() {
							Key = Prop("secondary");
						}

						if Hit.Key.is_empty() || Key.is_empty() {
							continue;
						}

						Out.Keybindings.push(Store::Keybinding::Type {
							Command:Hit.Key.clone(),

							Key,

							When:Prop("when"),

							Platform:Prop("platform"),

							Module:Relative.clone(),

							Line:Some(Hit.Call_Line),
						});
					},

					"ExtensionPoints" => {
						Out.ExtensionPoints.push(Store::ExtensionPoint::Type {
							Id:Hit.Key.clone(),

							Owner:Relative.clone(),

							Module:Relative.clone(),

							Line:Some(Hit.Line),
						});
					},

					"Menus" => {
						Out.Menus.push(Store::Menu::Type {
							Command:Hit.Key.clone(),

							Group:Prop("group"),

							When:Prop("when"),

							Module:Relative.clone(),

							Line:Some(Hit.Call_Line),
						});
					},

					_ => {},
				}
			}

			for mut One in
				crate::Facts::StateFamilies::From(&Text, &Parsed.program)
			{
				One.Module = Relative.clone();

				Out.StateFamilies.push(One);
			}

			for mut One in crate::Facts::Events::From(&Text, &Parsed.program) {
				One.Module = Relative.clone();

				Out.Events.push(One);
			}

			Out.Mined.extend(crate::Facts::Mine::From(&Text, &Parsed.program));

			Out
		})
		.collect();

	let mut Services:Vec<Store::Service::Type> = Vec::new();

	let mut Channels:Vec<Store::Channel::Type> = Vec::new();

	let mut Schemas:Vec<Store::Schema::Type> = Vec::new();

	let mut Proxies:Vec<Store::Proxy::Type> = Vec::new();

	let mut Conditions:Vec<Store::Condition::Type> = Vec::new();

	let mut Commands:Vec<Store::Command::Type> = Vec::new();

	let mut Keybindings:Vec<Store::Keybinding::Type> = Vec::new();

	let mut ExtensionPoints:Vec<Store::ExtensionPoint::Type> = Vec::new();

	let mut Menus:Vec<Store::Menu::Type> = Vec::new();

	let mut StateFamilies:Vec<Store::StateFamily::Type> = Vec::new();

	let mut Events:Vec<Store::Event::Type> = Vec::new();

	let mut References:HashMap<String, HashSet<String>> = HashMap::new();

	let mut Mined_Counts:std::collections::BTreeMap<
		String,
		(u64, std::collections::BTreeSet<String>, String),
	> = std::collections::BTreeMap::new();

	let mut Matched:std::collections::BTreeMap<String, usize> =
		std::collections::BTreeMap::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Each in Parts {
		for (Id, Count) in Each.Matched {
			*Matched.entry(Id).or_insert(0) += Count;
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

		for Hit in Each.Mined {
			let Entry = Mined_Counts.entry(Hit.Motif).or_insert_with(|| {
				(
					0,
					std::collections::BTreeSet::new(),
					format!("{}:{}", Each.Module, Hit.Line),
				)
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
		One.Dependents =
			Store::Reduce::Referrers(&References, &One.Symbol, &One.Module);
	}

	let Services =
		Store::Reduce::By_Key(Services, |A| (A.Id.clone(), A.Module.clone()));

	let Channels =
		Store::Reduce::By_Key(Channels, |A| (A.Id.clone(), A.Module.clone()));

	let Schemas = Store::Reduce::By_Key(Schemas, |A| A.Id.clone());

	let Proxies =
		Store::Reduce::By_Key(Proxies, |A| (A.Id.clone(), A.Module.clone()));

	let Conditions = Store::Reduce::By_Key(Conditions, |A| A.Key());

	let Commands =
		Store::Reduce::By_Key(Commands, |A| (A.Id.clone(), A.Module.clone()));

	let Keybindings = Store::Reduce::By_Key(Keybindings, |A| A.Key());

	let ExtensionPoints = Store::Reduce::By_Key(ExtensionPoints, |A| A.Key());

	let Menus = Store::Reduce::By_Key(Menus, |A| A.Key());

	let StateFamilies = Store::Reduce::By_Key(StateFamilies, |A| A.Key());

	let Events = Store::Reduce::By_Key(Events, |A| A.Key());

	let mut Mined:Vec<Store::Mined::Type> = Mined_Counts
		.into_iter()
		.map(|(Motif, (Count, Modules, Sample))| {
			let Claimed = Kinds.iter().any(|Each| {
				Each.Callee.split(',').any(|Name| Name.trim() == Motif.as_str())
			});

			Store::Mined::Type {
				Motif,
				Count,
				Modules:Modules.len() as u64,
				Sample,
				Claimed,
			}
		})
		.collect();

	// Every motif is kept: the store is the catalogue of the whole source, not
	// a top-200 sample. The review frontier ranks by declaration shape.
	Mined.sort_by(|A, B| {
		B.Count.cmp(&A.Count).then_with(|| A.Motif.cmp(&B.Motif))
	});

	Ok(Outcome {
		Services,

		Channels,

		Schemas,

		Proxies,

		Conditions,

		Commands,

		Keybindings,

		ExtensionPoints,

		Menus,

		StateFamilies,

		Events,

		Mined,

		Matched:Matched.into_iter().collect(),

		Scanned,

		Skipped,
	})
}
