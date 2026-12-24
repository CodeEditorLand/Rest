//! # Prerequisite::Proposal::Fn: generate the proposal registry
//!
//! ## Contract
//!
//! - `Fn(Directory: &Path, Eol: &str) -> Result<String, Vec<String>>`: reads
//!   `vscode.proposed.<name>.d.ts` entries from `<Directory>` and renders
//!   `extensionsApiProposals.ts` using `<Eol>` as line separator.
//! - `MUST` sort and deduplicate names so two runs of the same tree produce the
//!   same bytes (mechanism: `sort`/`dedup`).
//! - Refuses an unreadable directory or entry, or no proposal declarations, as
//!   `Err(Vec<String>)` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not read declaration contents; names come from file names only.
//! - Reproduces the base URL verbatim from `Base`; it does not validate the URL
//!   or the emitted TypeScript.

use std::path::Path;

use super::Base;
use super::Proposal;

/// Generate the registry from a declarations directory.
///
/// `Eol` is the line separator the emitted file uses; the caller decides,
/// because a checked-in file's separators are part of matching it.
///
/// # Errors
///
/// Returns one message per unreadable directory or entry, or one message when
/// no proposal declarations are found.
pub fn Fn(Directory:&Path, Eol:&str) -> Result<String, Vec<String>> {
	let Entries = R!(Take_Ok(std::fs::read_dir(Directory), Each, Cause, {
		return Err(vec![format!(
			"Cannot read {}: {}",
			Directory.display(),
			Cause
		)]);
	}));

	let mut Names:Vec<String> = Vec::new();

	for Each in Entries {
		let Entry = R!(Take_Ok(Each, Each, Cause, {
			return Err(vec![format!("Cannot read an entry: {}", Cause)]);
		}));

		match Proposal::Fn(&R!(Entry.file_name() |> Lossy)) {
			Some(Each) => {
				Names.push(Each);
			},

			None => {},
		}
	}

	if Names.is_empty() {
		return Err(vec![format!(
			"No API proposal declarations found in {}.",
			Directory.display()
		)]);
	}

	// Sorted and deduplicated: the registry is a set, and its order is part of
	// its bytes.
	Names.sort();

	Names.dedup();

	let Body = Names
		.iter()
		.map(|Each| {
			format!(
				"	{}: {{{Eol}		proposal: '{}/vscode.proposed.{}.d.ts',{Eol}	}}",
				Each,
				Base::Const,
				Each
			)
		})
		.collect::<Vec<String>>()
		.join(&format!(",{Eol}"));

	Ok([
		"/*---------------------------------------------------------------------------------------------".to_string(),

		" *  Copyright (c) Microsoft Corporation. All rights reserved.".to_string(),

		" *  Licensed under the MIT License. See License.txt in the project root for license information.".to_string(),

		" *--------------------------------------------------------------------------------------------*/".to_string(),

		String::new(),

		"// THIS IS A GENERATED FILE. DO NOT EDIT DIRECTLY.".to_string(),

		String::new(),

		"const _allApiProposals = {".to_string(),

		Body,

		"};".to_string(),

		"export const allApiProposals = Object.freeze<{ [proposalName: string]: Readonly<{ proposal: string }> }>(_allApiProposals);".to_string(),

		"export type ApiProposalName = keyof typeof _allApiProposals;".to_string(),

		String::new(),
	]
	.join(Eol))
}
