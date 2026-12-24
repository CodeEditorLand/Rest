//! # Inline::Runtime::Fn: replace every runtime import with its definition
//!
//! ## Contract
//!
//! - `Fn(<Code>) -> String`: replaces every import of one of the four OXC
//!   runtime helpers with that helper's definition under the imported local
//!   name, and rewrites the CommonJS require form.
//! - `MUST` leave an import or require of anything else exactly as emitted.
//!
//! ## Limits
//!
//! - Does not parse JavaScript; matches single-line default imports by text.
//! - Does not preserve a missing trailing newline.

/// Replace every runtime import with the definition it names.
pub fn Fn(Code:String) -> String {
	let Lines:Vec<String> = Code
		.lines()
		.map(|Line| {
			match Imported::Fn(Line) {
				Some((Name, Local)) => Definition::Fn(Name, Local),

				None => Line.to_string(),
			}
		})
		.collect();

	Hosted::Line::Block::Fn(&Lines)
}

use super::Helper::Definition;
use super::Helper::Imported;
