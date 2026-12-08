//! # Prerequisite::Proposal: the API proposal registry
//!
//! ## What this is
//!
//! Reads `src/vscode-dts/vscode.proposed.*.d.ts` and emits
//! `src/vs/platform/extensions/common/extensionsApiProposals.ts` - the file
//! upstream calls `compile-api-proposal-names` for.
//!
//! ## Why it exists
//!
//! The registry is a generated prerequisite: the workbench imports it, so a
//! compilation of upstream source cannot succeed without it, and upstream's own
//! build generates it before transpiling. Producing it here is the first step
//! of Rest replacing that build rather than reading its output.
//!
//! ## What it refuses
//!
//! - A silent empty registry: no proposal declarations is an error.
//! - An unstable order: names are sorted once, so two runs of the same tree
//!   produce the same bytes.
//! - A different URL shape: the address is part of the emitted file, and it is
//!   reproduced exactly rather than paraphrased.

use std::path::Path;

/// The declarations directory, relative to the upstream repository root.
pub const SOURCE:&str = "src/vscode-dts";

/// The file the registry is written to, relative to the repository root.
pub const DESTINATION:&str =
	"src/vs/platform/extensions/common/extensionsApiProposals.ts";

/// The base the proposal addresses are built from.
const BASE:&str =
	"https://raw.githubusercontent.com/microsoft/vscode/main/src/vscode-dts";

/// Generate the registry from a declarations directory.
///
/// `Eol` is the line separator the emitted file uses; the caller decides,
/// because a checked-in file's separators are part of matching it.
pub fn Fn(Directory:&Path, Eol:&str) -> Result<String, Vec<String>> {
	let Entries = match std::fs::read_dir(Directory) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Err(vec![format!(
				"Cannot read {}: {}",
				Directory.display(),
				Cause
			)]);
		},
	};

	let mut Names:Vec<String> = Vec::new();

	for Each in Entries {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(Cause) => {
				return Err(vec![format!("Cannot read an entry: {}", Cause)]);
			},
		};

		let Name = Entry.file_name().to_string_lossy().to_string();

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
				Each, BASE, Each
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
