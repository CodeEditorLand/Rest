//! # Reach: what the tree actually reaches from an entry
//!
//! ## What this is
//!
//! Walks the compiled tree from one entry module, following static `import` /
//! `export ... from` specifiers, and reports how much of the tree is reachable
//! - in files and in bytes.
//!
//! ## Why it exists
//!
//! The tree ships every module the compiler emitted (8,612 files, 133 MB) and
//! the consumer copies all of it. Some fraction of that is never imported by
//! anything the product loads. Nothing measured that fraction, so every
//! "lean out" argument was a guess: pruning `*.md` saves kilobytes, excluding
//! a directory risks breaking a feature, and bundling needs a bundler.
//!
//! Reachability is the cheap, sound question underneath all three: a module
//! that no entry reaches cannot affect behaviour, and Rest already parses
//! every file, so it can answer without a bundler, without a package manager,
//! and without touching the emitted bytes.
//!
//! ## What it refuses
//!
//! - A guess: the numbers are counted from the files, not estimated.
//! - A silent miss: an unresolvable relative specifier is counted and reported,
//!   because that is a graph hole rather than a leaf.
//!
//! ## Limits
//!
//! Dynamic `import()` is not followed yet, so the reachable set is a lower
//! bound - it can under-count what a lazy path loads at runtime, and therefore
//! over-count what is prunable. Pruning must wait until dynamic imports are
//! followed.
//!
//! ## Schema index
//!
//! `Reach` declares the operation and its one relation, the entry list.

use std::{
	collections::BTreeSet,
	path::{Component, Path, PathBuf},
};

use anyhow::Result;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	ExportAllDeclaration,
	ExportFromDeclaration,
	Expression,
	ImportDeclaration,
	ImportExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use rayon::prelude::*;

use crate::Layout;

pub mod Explore;

/// The modules reachable from a set of entry paths, and how many relative
/// specifiers resolved nowhere.
pub fn Reachable(Base:&Path, Roots:&[&str]) -> (BTreeSet<PathBuf>, usize) {
	let mut Seen:BTreeSet<PathBuf> = BTreeSet::new();

	let mut Frontier:Vec<PathBuf> = Vec::new();

	let mut Unresolved:usize = 0;

	for Each in Roots {
		let Start = Base.join(Each);

		if Start.is_file() && Seen.insert(Start.clone()) {
			Frontier.push(Start);
		}
	}

	// The graph is walked one breadth-first level at a time: every file in a
	// level is its own read and parse, so the level runs on rayon's pool and
	// the next frontier is merged in the parent's order. The reachable set
	// and the unresolved count are identical to a sequential BFS.
	while !Frontier.is_empty() {
		let Expanded:Vec<(Vec<PathBuf>, usize)> = Frontier
			.par_iter()
			.map(|File:&PathBuf| -> (Vec<PathBuf>, usize) {
				let mut Next:Vec<PathBuf> = Vec::new();

				let mut Missing = 0usize;

				let Text = match std::fs::read_to_string(File) {
					Ok(Each) => Each,

					Err(_) => return (Next, Missing),
				};

				for Specifier in Specifiers(&Text, File) {
					match Resolve(File, &Specifier) {
						Some(Resolved) => Next.push(Resolved),

						// A bare specifier is a package, not a tree module;
						// only a relative one that resolves nowhere is a graph
						// hole.
						None => {
							if Specifier.starts_with('.') {
								Missing += 1;
							}
						},
					}
				}

				(Next, Missing)
			})
			.collect();

		let mut NextFrontier:Vec<PathBuf> = Vec::new();

		for (Next, Missing) in Expanded {
			Unresolved += Missing;

			for Each in Next {
				if Seen.insert(Each.clone()) {
					NextFrontier.push(Each);
				}
			}
		}

		Frontier = NextFrontier;
	}

	(Seen, Unresolved)
}

/// What one feature costs, by functionality rather than by file.
///
/// A feature is named by the modules that implement it. The modules it owns are
/// the ones reachable from the product's entries that are no longer reachable
/// once the feature's own entries are removed - computed, never listed. Nothing
/// is pruned here: the answer is a measurement, so the decision is reviewable
/// before a file disappears.
///
/// This is the replacement for pattern-based exclusion. A path pattern says
/// "this file does not ship", which is a second, hand-maintained answer to a
/// question the graph can answer; it also drifts (measured 2026-12-14: the
/// `BuiltIn` family and the placement's own list disagreed in both directions).
pub fn Cost(
	Feature:&[&str],

	Paths:&Layout::Struct,

	Entries:&[&str],
) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Out);

	let (All, _) = Reachable(&Base, Entries);

	let Kept:Vec<&str> = Entries
		.iter()
		.copied()
		.filter(|Each| !Feature.contains(Each))
		.collect();

	let (Remaining, _) = Reachable(&Base, &Kept);

	let Lost:Vec<&PathBuf> = All.difference(&Remaining).collect();

	let Bytes:u64 = Lost
		.iter()
		.filter_map(|Each| std::fs::metadata(Each).ok())
		.map(|Each| Each.len())
		.sum();

	println!(
		"feature	{} entr(ies) own {} module(s), {:.1} MB",
		Feature.len(),
		Lost.len(),
		Bytes as f64 / 1_048_576.0
	);

	Ok(())
}

/// Report how much of the tree the entries reach.
pub fn Fn(Paths:&Layout::Struct, Entries:&[&str]) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Out);

	let (Seen, Unresolved) = Reachable(&Base, Entries);

	let mut Total:usize = 0;

	let mut TotalBytes:u64 = 0;

	let mut ReachedBytes:u64 = 0;

	let mut Reached:usize = 0;

	let Files:Vec<PathBuf> = walkdir::WalkDir::new(&Base)
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(|Entry| {
			Entry.file_type().is_file()
				&& crate::Classify::Extension::Fn(Entry.path()) == Some("js")
		})
		.map(|Entry| Entry.path().to_path_buf())
		.collect();

	// One metadata stat per file, so the count runs on the pool and the
	// totals are folded in file order.
	let Counted:Vec<(bool, u64)> = Files
		.par_iter()
		.map(|Path:&PathBuf| -> (bool, u64) {
			let Bytes =
				std::fs::metadata(Path).map(|Each| Each.len()).unwrap_or(0);

			(Seen.contains(Path), Bytes)
		})
		.collect();

	for (ReachedOne, Bytes) in Counted {
		Total += 1;

		TotalBytes += Bytes;

		if ReachedOne {
			Reached += 1;

			ReachedBytes += Bytes;
		}
	}

	println!(
		"reach\t{}/{} modules, {:.1}/{:.1} MB reachable, {} relative \
		 specifier(s) unresolved",
		Reached,
		Total,
		ReachedBytes as f64 / 1_048_576.0,
		TotalBytes as f64 / 1_048_576.0,
		Unresolved
	);

	Ok(())
}

/// Every module specifier in one file, collected by walking the OXC AST.
///
/// A visitor rather than a top-level statement scan: dynamic `import()` is an
/// expression and can sit anywhere (inside a function, a conditional, an
/// object literal), so only a real walk sees all of them. Reading the source
/// text for `import(` would also match the same characters inside a string or
/// a comment.
pub(crate) fn Specifiers(Text:&str, File:&Path) -> Vec<String> {
	let Allocator = Allocator::default();

	let Kind = crate::Classify::SourceType::Fn(&File.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Collector.Out
}

/// Collects import specifiers from anywhere in a module.
struct Collector {
	Out:Vec<String>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It:&ExportAllDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_export_from_declaration(&mut self, It:&ExportFromDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_import_expression(&mut self, It:&ImportExpression<'a>) {
		match &It.source {
			Expression::StringLiteral(Each) => {
				match Each.value.as_str() {
					Some(Each) => {
						self.Out.push(Each.to_string());
					},

					None => {},
				}
			},

			_ => {},
		}

		walk::walk_import_expression(self, It);
	}
}

/// Resolve a relative specifier against the importing file.
fn Resolve(From:&Path, Specifier:&str) -> Option<PathBuf> {
	if !Specifier.starts_with('.') {
		return None;
	}

	let Joined = From.parent()?.join(Specifier);

	let Normalised = Normalise(&Joined)?;

	match Normalised.extension().is_some() {
		true => Normalised.is_file().then_some(Normalised),

		false => {
			let WithJs = Normalised.with_extension("js");

			match WithJs.is_file() {
				true => Some(WithJs),

				false => {
					let Index = Normalised.join("index.js");

					Index.is_file().then_some(Index)
				},
			}
		},
	}
}

/// Collapse `..` and `.` without touching the filesystem.
fn Normalise(Path:&Path) -> Option<PathBuf> {
	let mut Out:Vec<Component> = Vec::new();

	for Each in Path.components() {
		match Each {
			Component::CurDir => {},

			Component::ParentDir => {
				match Out.last() {
					Some(Component::Normal(_)) => {
						Out.pop();
					},

					_ => Out.push(Each),
				}
			},

			_ => Out.push(Each),
		}
	}

	let mut Result = PathBuf::new();

	for Each in Out {
		Result.push(Each.as_os_str());
	}

	Some(Result)
}
