//! # Fact::Scan: one OXC pass over the upstream source for every fact
//!
//! ## Contract
//!
//! - `Fn(<Paths>) -> anyhow::Result<Outcome::Struct>`: derives every fact from
//!   one walk
//!   of the upstream source with the default fact kinds.
//! - `With(<Paths>, <Kinds>) -> anyhow::Result<Outcome::Struct>`: the same walk
//!   with
//!   the given declared kinds plus any promoted from the store.
//! - `Outcome`: every derived record family plus `Matched`, `Scanned` and
//!   `Skipped` coverage counts.
//! - `MUST` read each candidate file once and share that text between the enum
//!   pre-pass and the per-file collectors, so every collector sees the same
//!   enum table (mechanism: `Source` read in `With`, `Enums::Scan`).
//! - Refuses a file that does not parse as a guess: it is counted in `Skipped`,
//!   not scanned (mechanism: `Partial::Struct` flag).
//! - `MUST` merge per-file results in walk order, so record lists keep the
//!   order a sequential pass produced (mechanism: ordered `Vec` fold in
//!   `Merge::Fn`).
//!
//! ## Limits
//!
//! - A file whose text mentions `enum ` is parsed twice: once in the enum
//!   pre-pass and once in `Collect::Fn`, because the cross-file table must be
//!   complete before any per-file collector runs and an OXC `Program` borrows
//!   its allocator, so the AST cannot cross that barrier without a larger
//!   refactor. Every candidate file is read from disk once, and every file
//!   without `enum ` is parsed once.
//! - Test fixtures are excluded by `File::Fn` by path segment and file name; a
//!   test helper outside a test directory or without a `.test.` name is still
//!   selected.
//! - Does not validate or repair a parse error; a skipped file contributes no
//!   records.
//!
//! Because: each fact once had its own walk, read, hash and parse of the whole
//! tree; one read per file feeds both the enum pre-pass and every collector's
//! AST walk.

pub mod Collect;

pub mod File;

pub mod History;

pub mod Merge;

pub mod Outcome;

pub mod Partial;

use std::path::Path;

use rayon::prelude::*;

use crate::Layout;

/// One candidate file: its path, walk-relative name and the text read once
/// for both the enum pre-pass and the per-file collector.
///
/// Implementation detail: `Source` is the walk's own carrier, used only by
/// `With`.
struct Source {
	Path:std::path::PathBuf,

	Relative:String,

	Text:Option<String>,
}

/// Derive all facts from one walk of the upstream source with the declared
/// fact kinds.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome::Struct> {
	With(Paths, crate::Fact::Kinds::Static())
}

/// Derive all facts from one walk with the given fact kinds: the declared
/// kinds plus any promoted from the store.
pub fn With(
	Paths:&Layout::Struct,

	Kinds:&[Store::FactKind::Type],
) -> anyhow::Result<Outcome::Struct> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	// Collect the candidate files first, in walk order; each file is then
	// read once and the read, digest, parse and collectors of each file run
	// on rayon's work-stealing pool. The per-file results are merged below in
	// walk order, so the record lists keep the order a sequential pass
	// produced.
	let Paths = File::Fn(&Root);

	// Read every candidate file once, in walk order, so the enum pre-pass and
	// the per-file collector share the same text. A read failure stays as
	// `None` and is counted as `Skipped` by the collector.
	let Sources:Vec<Source> = Paths
		.into_par_iter()
		.map(|(Path, Relative):(std::path::PathBuf, String)| {
			let Text = std::fs::read_to_string(&Path).ok();

			Source { Path, Relative, Text }
		})
		.collect();

	// The cross-file key table (`Enum.Member -> value` plus the all-caps
	// string constants `NAME -> value`) is a cheap pre-pass over the
	// already-read text: only files whose text mentions `enum ` or
	// `const ` are parsed, and every per-file collector sees the same table,
	// so a cross-file enum member or imported `const` channel id resolves.
	let Enums = {
		let Enum_Texts:Vec<(&std::path::Path, &str)> = Sources
			.iter()
			.filter_map(|Each| {
				Each.Text.as_deref().map(|Text| (Each.Path.as_path(), Text))
			})
			.collect();

		let mut Table = crate::Fact::Enums::Scan(&Enum_Texts);

		for (Key, Value) in crate::Fact::Consts::Scan(&Enum_Texts) {
			Table.insert(Key, Value);
		}

		Table
	};

	let Parts:Vec<Partial::Struct> = Sources
		.into_par_iter()
		.map(|Each| {
			Collect::Fn(
				&Each.Path,
				&Each.Relative,
				Each.Text.as_deref(),
				Kinds,
				&Enums,
			)
		})
		.collect();

	Ok(Merge::Fn(Parts, Kinds))
}
