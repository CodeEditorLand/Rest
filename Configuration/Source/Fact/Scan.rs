//! # Fact::Scan: one OXC pass over the upstream source for every fact
//!
//! ## Contract
//!
//! - `Fn(<Paths>) -> anyhow::Result<Outcome>`: derives every fact from one walk
//!   of the upstream source with the default fact kinds.
//! - `With(<Paths>, <Kinds>) -> anyhow::Result<Outcome>`: the same walk with
//!   the given declared kinds plus any promoted from the store.
//! - `Outcome`: every derived record family plus `Matched`, `Scanned` and
//!   `Skipped` coverage counts.
//! - `MUST` parse each candidate file once; the enum pre-pass and the per-file
//!   collectors share the same AST and enum table (mechanism: `Collect::Fn`).
//! - Refuses a file that does not parse as a guess: it is counted in `Skipped`,
//!   not scanned (mechanism: `Partial::Struct` flag).
//! - `MUST` merge per-file results in walk order, so record lists keep the
//!   order a sequential pass produced (mechanism: ordered `Vec` fold in
//!   `Merge::Fn`).
//!
//! ## Limits
//!
//! - Does not exclude test fixtures: `File::Fn` selects every `.ts`/`.tsx` file
//!   under the source root, tests included.
//! - Does not validate or repair a parse error; a skipped file contributes no
//!   records.
//!
//! Because: each fact once had its own walk, read, hash and parse of the whole
//! tree; one pass does the I/O and parse once and every collector is an AST
//! walk over an already-parsed program.

pub mod Collect;

pub mod File;

pub mod Merge;

pub mod Partial;

use std::path::Path;

use rayon::prelude::*;

use crate::Layout;

/// Every derived record and the coverage of the pass.
pub struct Outcome {
	/// Declared service ids with side and dependents.
	pub Services:Vec<Store::Service::Type>,

	/// Consumers derived from the service and reference maps.
	pub Consumers:Vec<Store::Consumer::Type>,

	/// Channel ids declared by services.
	pub Channels:Vec<Store::Channel::Type>,

	/// Top-level TypeScript declaration schemas.
	pub Schemas:Vec<Store::Schema::Type>,

	/// Proxy interfaces.
	pub Proxies:Vec<Store::Proxy::Type>,

	/// Condition expressions (`when` clauses).
	pub Conditions:Vec<Store::Condition::Type>,

	/// Command ids.
	pub Commands:Vec<Store::Command::Type>,

	/// Keybinding rows matched by the generic matcher.
	pub Keybindings:Vec<Store::Keybinding::Type>,

	/// Extension point ids.
	pub ExtensionPoints:Vec<Store::ExtensionPoint::Type>,

	/// Menu command rows.
	pub Menus:Vec<Store::Menu::Type>,

	/// Const state enums as families.
	pub StateFamilies:Vec<Store::StateFamily::Type>,

	/// `onDid*` and `onWill*` event members.
	pub Events:Vec<Store::Event::Type>,

	/// IPC, extension-API, Tauri and channel surface rows.
	pub Surfaces:Vec<Store::Surface::Type>,

	/// Mined call motifs with counts and samples.
	pub Mined:Vec<Store::Mined::Type>,

	/// Prompt and agent source folders the pointer file declares.
	pub PromptLocations:Vec<Common::Agent::Directory::Row>,

	/// Upstream exported constants reflected from the pointer files.
	pub Constants:Vec<crate::Fact::Constants::Row>,

	/// Hits per `FactKind` id (including promoted kinds): the matcher's
	/// coverage of the declared patterns.
	pub Matched:Vec<(String, usize)>,

	/// Files read, parsed and collected.
	pub Scanned:usize,

	/// Files skipped because the read or parse failed.
	pub Skipped:usize,
}

/// Derive all facts from one walk of the upstream source with the declared
/// fact kinds.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome> {
	With(Paths, &crate::Fact::Kinds::Defaults())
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
	let Enums = crate::Fact::Enums::Scan(&Paths);

	let Parts:Vec<Partial::Struct> = Paths
		.par_iter()
		.map(|(Path, Relative):&(std::path::PathBuf, String)| {
			Collect::Fn(Path, Relative, Kinds, &Enums)
		})
		.collect();

	Ok(Merge::Fn(Parts, Kinds))
}
