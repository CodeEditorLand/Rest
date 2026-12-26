//! # Compiler::Stage::Format::Stamp: put the provenance banner above a module
//!
//! ## Contract
//!
//! - `Fn(String, &str) -> String`: puts the provenance banner above the module,
//!   after a shebang when present.
//!
//! ## Limits
//!
//! - It finds the first newline only.

/// Put the provenance banner above the module, after a shebang when present.
pub(super) fn Fn(Code:String, Producer:&str) -> String {

	let Banner = Hosted::Provenance::Line::Fn(Producer);

	match Code.starts_with("#!") {
		true => {
			match Code.find('\n') {
				Some(Index) => {
					format!(
						"{}\n{Banner}\n{}",

						&Code[..Index],

						&Code[Index + 1..]
					)
				},

				None => format!("{Code}\n{Banner}\n"),
			}
		},

		false => format!("{Banner}\n{Code}"),
	}
}
