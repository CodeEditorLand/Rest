//! # NLS::Extract::Read::Tree: every default message under one tree
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<String>`: walks `<Root>` in sorted path order,
//!   reads every module source (never the generated `nls.messages.*` or a
//!   `.d.ts` declaration), and concatenates the messages over them.
//!
//! ## Limits
//!
//! - Skips a file it cannot read or whose type is unknown; does not report the
//!   refusal.

/// Every default message under one compiled tree, in sorted file and source
/// order.
pub fn Fn(Root:&Path) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Ok(Entry) = Each else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy();

		if Name == "nls.messages.js" || Name == "nls.messages.json" {
			continue;
		}

		if Name.ends_with(".d.ts") {
			continue;
		}

		let Kind = match Syntactic::TypeScript::SourceType::Fn::Fn(Entry.path())

		{
			Some(Kind) => Kind,

			None => continue,
		};

		let Ok(Text) = Hosted::Scan::File::Text(&Entry.path()) else {
			continue;
		};

		Out.extend(Messages_With::Fn(&Text, Kind));
	}

	Out
}

use std::path::Path;

use super::super::Helper::Messages_With;
