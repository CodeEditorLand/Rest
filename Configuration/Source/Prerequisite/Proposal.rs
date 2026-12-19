//! # Prerequisite::Proposal: the API proposal registry
//!
//! ## Contract
//!
//! - `Fn(Directory: &Path, Eol: &str) -> Result<String, Vec<String>>`: reads
//!   `vscode.proposed.<name>.d.ts` entries from `<Directory>` and renders
//!   `extensionsApiProposals.ts` using `<Eol>` as line separator.
//! - `MUST` sort and deduplicate names so two runs of the same tree produce
//!   the same bytes (mechanism: `sort`/`dedup`).
//! - Refuses an unreadable directory or entry, or no proposal declarations, as
//!   `Err(Vec<String>)` (mechanism: `Result`/`match`).
//! - Refuses a file name that does not match `vscode.proposed.<name>.d.ts`
//!   with an alphanumeric `<name>`: it is ignored (mechanism: `Proposal`
//!   returning `None`).
//!
//! ## Limits
//!
//! - Does not read declaration contents; names come from file names only.
//! - Reproduces the base URL verbatim from `Base`; it does not validate the
//!   URL or the emitted TypeScript.
//!
//! Implementation detail: `Base` and `Proposal` are private helpers used only
//! by `Fn`.

use std::path::Path;

pub mod Destination;

pub mod Source;

/// The base the proposal addresses are built from.
const Base:&str =
	"https://raw.githubusercontent.com/microsoft/vscode/main/src/vscode-dts";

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

		let Name = R!(Entry.file_name() |> Lossy);

		match Proposal(&Name) {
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
				Each, Base, Each
			)
		})
		.collect::<Vec<String>>()
		.join(&format!(",{Eol}"));

	let Text = [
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
	.join(Eol);

	Ok(Text)
}

/// The proposal a file name declares, when it declares one.
///
/// `vscode.proposed.<name>.d.ts` is the identity upstream uses; a name is
/// letters and digits, and nothing else counts.
fn Proposal(Name:&str) -> Option<String> {
	let Rest = Name.strip_prefix("vscode.proposed.")?;

	let Rest = Rest.strip_suffix(".d.ts")?;

	match Rest.is_empty() {
		true => None,

		false => {
			match Rest.chars().all(|Each| Each.is_ascii_alphanumeric()) {
				true => Some(Rest.to_string()),

				false => None,
			}
		},
	}
}
