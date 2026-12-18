//! # Facts::Scan: one OXC pass over the upstream source for every fact
//!
//! ## What this is
//!
//! The pass: `File` names the candidates, `Collect` reads, digests and parses
//! each file once and feeds every collector from the same AST, and `Merge`
//! folds the per-file results into the outcome. This file owns the order.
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
//! - An order that depends on timing: the per-file results are merged in walk
//!   order, so the record lists keep the order a sequential pass produced.

pub mod Collect;

pub mod File;

pub mod Merge;

pub mod Partial;

use std::path::Path;

use rayon::prelude::*;

use crate::Layout;

/// Every derived record and the coverage of the pass.
pub struct Outcome {
	pub Services:Vec<Store::Service::Type>,

	pub Consumers:Vec<Store::Consumer::Type>,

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

	pub Surfaces:Vec<Store::Surface::Type>,

	pub Mined:Vec<Store::Mined::Type>,

	/// Hits per `FactKind` id (including promoted kinds): the matcher's
	/// coverage of the declared patterns.
	pub Matched:Vec<(String, usize)>,

	pub Scanned:usize,

	pub Skipped:usize,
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
	let Paths = File::Fn(&Root);

	// The enum table (`Enum.Member -> value`) is a cheap pre-pass: only files
	// whose text mentions `enum ` are parsed, and every per-file collector
	// sees the same table, so a cross-file enum member channel id resolves.
	let Enums = crate::Facts::Enums::Scan(&Paths);

	let Parts:Vec<Partial::Struct> = Paths
		.par_iter()
		.map(|(Path, Relative):&(std::path::PathBuf, String)| {
			Collect::Fn(Path, Relative, Kinds, &Enums)
		})
		.collect();

	Ok(Merge::Fn(Parts, Kinds))
}
