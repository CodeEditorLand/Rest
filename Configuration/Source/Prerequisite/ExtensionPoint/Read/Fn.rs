//! # Prerequisite::ExtensionPoint::Read::Fn: collect every registered name
//!
//! ## Contract
//!
//! - `Fn(Root: &Path) -> Result<Found, Vec<String>>`: walks `.ts` files below
//!   `<Root>` (excluding `.d.ts`), collects extension point names from
//!   `registerExtensionPoint` calls and resolves constant and parameter
//!   descriptors across the tree; returns names and the unresolved count.
//! - Refuses a tree with no TypeScript sources as `Err(Vec<String>)`.
//!
//! ## Limits
//!
//! - A file that fails to parse is skipped; a read failure in the second pass
//!   returns an empty per-file collector.
//! - Unresolved cases are only counted, not validated.

/// Collect every extension point name registered below `Root`.
///
/// # Errors
///
/// Returns one message when no TypeScript sources are found, and one message
/// per unreadable file in the first pass.
pub fn Fn(Root:&Path) -> Result<Found, Vec<String>> {
	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Collect::Fn(Root, &mut Files);

	if Files.is_empty() {
		return Err(vec![format!(
			"No TypeScript sources found in {}.",
			Root.display()
		)]);
	}

	Files.sort();

	// The collector owns only strings, so one instance spans every file: a
	// descriptor is declared in one module, registered in a second, and its
	// parameter is supplied by call sites in a third.
	// First pass: every object-literal constant that names an extension point,
	// by the name it is declared under. Each file is its own read and parse,
	// so the pass runs on rayon's pool and the constants are merged in sorted
	// file order.
	let Parts:Vec<Result<Vec<(String, String)>, Vec<String>>> = Files
		.par_iter()
		.map(|Each| -> Result<Vec<(String, String)>, Vec<String>> {
			let Text =
				R!(Take_Ok(std::fs::read_to_string(Each), Text, Cause, {
					return Err(vec![format!(
						"Cannot read {}: {}",
						Each.display(),
						Cause
					)]);
				}));

			let Allocator = Allocator::default();

			let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
				&Allocator,
				&Text,
				SourceType::ts(),
			);

			let mut Local:Vec<(String, String)> = Vec::new();

			// A file that does not parse is not a declaration site; upstream's
			// extractor reads the same tree with the same tolerance.
			if Parsed.diagnostics.has_errors() {
				return Ok(Local);
			}

			Index::Fn(&Parsed.program, &mut Local);

			Ok(Local)
		})
		.collect();

	let mut Constants:HashMap<String, String> = HashMap::new();

	for Each in Parts {
		for (Name, Value) in Each? {
			Constants.insert(Name, Value);
		}
	}

	let Shared = Arc::new(Constants);

	// Second pass: the call sites and the registrations. Each file gets its
	// own collector over the shared constants; the per-file results are
	// merged below in sorted file order, so pending registrations and call
	// argument lists keep the order the sequential pass produced.
	let Parts:Vec<Collector> = Files
		.par_iter()
		.map(|Each| {
			let mut Local = Collector {
				Constants:Arc::clone(&Shared),
				..Collector::default()
			};

			let Text = R!(Take_Ok_Or(
				std::fs::read_to_string(Each),
				Text,
				_,
				return Local
			));

			let Allocator = Allocator::default();

			let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
				&Allocator,
				&Text,
				SourceType::ts(),
			);

			if Parsed.diagnostics.has_errors() {
				return Local;
			}

			Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Local);

			Local
		})
		.collect();

	let mut Collector =
		Collector { Constants:Arc::clone(&Shared), ..Collector::default() };

	for Part in Parts {
		Collector.Names.extend(Part.Names);

		Collector.Unresolved += Part.Unresolved;

		Collector.Pending.extend(Part.Pending);

		for (Function, Calls) in Part.Calls {
			Collector.Calls.entry(Function).or_default().extend(Calls);
		}
	}

	Collector.Resolve();

	Ok(Found { Names:Collector.Names, Unresolved:Collector.Unresolved })
}

use std::{collections::HashMap, path::Path, sync::Arc};

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::SourceType;
use rayon::prelude::*;

use super::super::{
	Contract::Found::Struct as Found,
	Index::{Collect, Index},
	Visit::Collector::Struct as Collector,
};
