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

use std::{
	collections::{HashMap, HashSet},
	path::Path,
};

use oxc_allocator::Allocator;
use oxc_parser::Parser;

use crate::Layout;

/// Every derived record and the coverage of the pass.
pub struct Outcome {
	pub Services:Vec<Store::Service::Type>,

	pub Channels:Vec<Store::Channel::Type>,

	pub Schemas:Vec<Store::Schema::Type>,

	pub Proxies:Vec<Store::Proxy::Type>,

	pub Conditions:Vec<Store::Condition::Type>,

	pub Commands:Vec<Store::Command::Type>,

	pub Scanned:usize,

	pub Skipped:usize,
}

/// Derive all facts from one walk of the upstream source.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	let mut Services:Vec<Store::Service::Type> = Vec::new();

	let mut Channels:Vec<Store::Channel::Type> = Vec::new();

	let mut Schemas:Vec<Store::Schema::Type> = Vec::new();

	let mut Proxies:Vec<Store::Proxy::Type> = Vec::new();

	let mut Conditions:Vec<Store::Condition::Type> = Vec::new();

	let mut Commands:Vec<Store::Command::Type> = Vec::new();

	let mut References:HashMap<String, HashSet<String>> = HashMap::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Each in walkdir::WalkDir::new(&Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if crate::Classify::Extension::Fn(Path) != Some("ts") {
			continue;
		}

		let Relative = Path
			.strip_prefix(&Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		if Relative.contains("/test/") || Relative.starts_with("test/") {
			continue;
		}

		let Text = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			},
		};

		let Sha = Store::Model::Digest_Of(&Text);

		let Allocator = Allocator::default();

		let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

		let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

		if !Parsed.diagnostics.is_empty() {
			Skipped += 1;

			continue;
		}

		Scanned += 1;

		let Side = crate::Facts::Services::Side_Of(&Relative);

		let (Found, Names) =
			crate::Facts::Services::From(&Text, &Parsed.program);

		for mut One in Found {
			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Services.push(One);
		}

		for Name in Names {
			References.entry(Name).or_default().insert(Relative.clone());
		}

		for mut One in crate::Facts::Channels::From(&Text, &Parsed.program) {
			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Channels.push(One);
		}

		for mut One in crate::Facts::Schemas::From(&Text, &Parsed.program) {
			One.Id = format!("{}#{}", Relative, One.Name);

			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Schemas.push(One);
		}

		for mut One in crate::Facts::Proxies::From(&Text, &Parsed.program) {
			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Proxies.push(One);
		}

		for mut One in crate::Facts::Conditions::From(&Text, &Parsed.program) {
			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Conditions.push(One);
		}

		for mut One in crate::Facts::Commands::From(&Text, &Parsed.program) {
			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = Side.clone();

			Commands.push(One);
		}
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

	Ok(Outcome {
		Services,

		Channels,

		Schemas,

		Proxies,

		Conditions,

		Commands,

		Scanned,

		Skipped,
	})
}
