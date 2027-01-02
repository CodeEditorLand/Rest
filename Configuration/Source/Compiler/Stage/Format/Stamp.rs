//! # Compiler::Stage::Format::Stamp: put the provenance banner above a module
//!
//! ## Contract
//!
//! - `Fn(String, &str, Option<&str>) -> String`: puts the provenance banner
//!   above the module, after a shebang when present, followed by the generated
//!   JSDoc header and one blank line when a header was derived.
//!
//! ## Limits
//!
//! - It finds the first newline only.

/// Put the provenance banner above the module, after a shebang when present,
/// followed by the generated JSDoc header and a blank line when present.
pub(super) fn Fn(Code: String, Producer: &str, Header: Option<&str>) -> String {
	let Banner = Hosted::Provenance::Line::Fn(Producer);

	let Head = match Header {
		Some(Each) => format!("{Banner}\n{Each}\n\n"),

		None => format!("{Banner}\n"),
	};

	match Code.starts_with("#!") {
		true => {
			match Code.find('\n') {
				Some(Index) => {
					format!("{}\n{Head}{}", &Code[..Index], &Code[Index + 1..])
				},

				None => format!("{Code}\n{Head}"),
			}
		},

		false => format!("{Head}{Code}"),
	}
}
