//! # Fact::Scan::History::ReplayText: one blob text replayed through the collector
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Rev>, <Date>, <Text>, <Blob>) -> Receipt::Struct`: runs the
//!   same `Scan::Collect::Fn` the current-tree pass uses (default kinds, empty
//!   enum table) over `<Text>` and returns the receipt with the sorted
//!   `kind|id` list and its SHA-256 digest.
//! - `MUST` deduplicate and sort the `kind|id` list before digesting it
//!   (mechanism: `sort` + `dedup`).
//!
//! ## Limits
//!
//! - Records counts and the id list only; the collected rows are dropped.
//! - The enum table is empty, so a cross-file enum channel id does not resolve
//!   in a replay.

/// Replay one blob text through the same collector the current-tree pass uses.
pub fn Fn(
	Path:&str,

	Rev:&str,

	Date:&str,

	Text:&str,

	Blob:&str,
) -> super::super::Contract::Receipt::Struct {
	let Kinds = crate::Fact::Analysis::Kinds::Static::Fn();

	let Enums = BBTreeMap::new();

	let Part = crate::Fact::Scan::Collect::Fn(
		Path::new(Path),
		Path,
		Some(Text),
		Kinds,
		&Enums,
	);

	let mut Ids:Vec<String> = Vec::new();

	for Each in &Part.Services {
		Ids.push(format!("service|{}", Each.ID));
	}

	for Each in &Part.Channels {
		Ids.push(format!("channel|{}", Each.ID));
	}

	for Each in &Part.Commands {
		Ids.push(format!("command|{}", Each.ID));
	}

	for Each in &Part.Schemas {
		Ids.push(format!("schema|{}", Each.Name));
	}

	Ids.sort();

	Ids.dedup();

	let Digest = Projective::File::Digest_Of::Fn(&Ids.join("\n"));

	super::super::Contract::Receipt::Struct {
		Rev:Rev.to_string(),

		Date:Date.to_string(),

		Blob:Blob.to_string(),

		Digest,

		Scanned:Part.Scanned,

		Skipped:Part.Skipped,

		Services:Part.Services.len(),

		Channels:Part.Channels.len(),

		Commands:Part.Commands.len(),

		Schemas:Part.Schemas.len(),

		Ids,
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
