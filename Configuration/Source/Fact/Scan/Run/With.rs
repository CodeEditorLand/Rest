//! # Fact::Scan::Run::With: derive all facts with the given kinds
//!
//! ## Contract
//!
//! - `Fn(<Paths>, <Kinds>) -> anyhow::Result<Outcome::Struct>`: derives every
//!   fact from one walk with the given declared kinds plus any promoted from
//!   the store.
//! - `MUST` read each candidate file once and share that text between the enum
//!   pre-pass and the per-file collectors.
//! - `MUST` merge per-file results in walk order.
//!
//! ## Limits
//!
//! - A file whose text mentions `enum ` is parsed twice.

/// Derive all facts from one walk with the given fact kinds: the declared
/// kinds plus any promoted from the store.
pub fn Fn(
	Paths:&Layout::Struct,

	Kinds:&[Store::Knowledge::FactKind::Type],
) -> anyhow::Result<super::super::Outcome::Struct> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	// Collect the candidate files first, in walk order; each file is then
	// read once and the read, digest, parse and collectors of each file run
	// on rayon's work-stealing pool. The per-file results are merged below in
	// walk order, so the record lists keep the order a sequential pass
	// produced.
	let Paths = super::super::File::Fn::Fn(&Root);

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

		let mut Table =
			crate::Fact::Member::Enums::Scan::Fn(&Enum_Texts);

		for (Key, Value) in
			crate::Fact::Member::Consts::Scan::Fn(&Enum_Texts)
		{
			Table.insert(Key, Value);
		}

		Table
	};

	let Parts:Vec<super::super::Partial::Struct> = Sources
		.into_par_iter()
		.map(|Each| {
			super::super::Collect::Fn(
				&Each.Path,
				&Each.Relative,
				Each.Text.as_deref(),
				Kinds,
				&Enums,
			)
		})
		.collect();

	Ok(super::super::Merge::Fn(Parts, Kinds))
}

use std::path::Path;

use rayon::prelude::*;

use crate::Layout;

use super::Source::Struct as Source;
