//! # Prerequisite::ExtensionPoint::Read::JSON: render the names as JSON
//!
//! ## Contract
//!
//! - `Fn(Names: &BBTreeSet<String>, Eol: &str) -> String`: renders the names as
//!   the JSON array upstream commits, using `<Eol>` for line breaks, tab
//!   indentation and a trailing `<Eol>`. The array and every string are
//!   serialized by `serde_json`; only the line ending/indentation come from the
//!   contract formatter.
//!
//! ## Limits
//!
//! - Names are emitted in sorted set order, one per line.

/// The names as the JSON array upstream commits.
pub fn Fn(Names: &bbtree::unsync::BBTreeSet<String>, Eol: &str) -> String {
	let Values: Vec<&str> = Names.iter().map(String::as_str).collect();

	let mut Bytes: Vec<u8> = Vec::new();

	let mut Serializer = serde_json::Serializer::with_formatter(
		&mut Bytes,

		EolFormatter { Eol },
	);

	if Values.serialize(&mut Serializer).is_err() {
		return String::from("[]");
	}

	let mut Text = String::from_utf8(Bytes).unwrap_or_default();

	Text.push_str(Eol);

	Text
}

/// `serde_json` formatter for the upstream JSON array layout: `[` + Eol,
/// tab-indented string rows separated by `,` + Eol, then Eol + `]`.
struct EolFormatter<'a> {
	Eol: &'a str,
}

impl serde_json::ser::Formatter for EolFormatter<'_> {
	fn begin_array<W>(&mut self, Writer: &mut W) -> std::io::Result<()>
	where
		W: ?Sized + std::io::Write,
	{
		Writer.write_all(b"[")?;

		Writer.write_all(self.Eol.as_bytes())
	}

	fn end_array<W>(&mut self, Writer: &mut W) -> std::io::Result<()>
	where
		W: ?Sized + std::io::Write,
	{
		Writer.write_all(self.Eol.as_bytes())?;

		Writer.write_all(b"]")
	}

	fn begin_array_value<W>(
		&mut self,

		Writer: &mut W,

		First: bool,
	) -> std::io::Result<()>
	where
		W: ?Sized + std::io::Write,
	{
		if !First {
			Writer.write_all(b",")?;

			Writer.write_all(self.Eol.as_bytes())?;
		}

		Writer.write_all(b"\t")
	}

	fn end_array_value<W>(
		&mut self,

		_Writer: &mut W,
	) -> std::io::Result<()>
	where
		W: ?Sized + std::io::Write,
	{
		Ok(())
	}
}

#[cfg(test)]
mod Test {
	use super::Fn;

	#[test]
	fn preserves_tab_indented_array_layout_and_line_ending() {
		let Names = ["alpha", "beta"]
			.into_iter()
			.map(String::from)
			.collect::<bbtree::unsync::BBTreeSet<_>>();

		assert_eq!(
			Fn(&Names, "\n"),
			"[\n\t\"alpha\",\n\t\"beta\"\n]\n"
		);

		assert_eq!(
			Fn(&Names, "\r\n"),
			"[\r\n\t\"alpha\",\r\n\t\"beta\"\r\n]\r\n"
		);

		assert_eq!(Fn(&bbtree::unsync::BBTreeSet::new(), "\n"), "[\n\n]\n");
	}

	#[test]
	fn escapes_strings_through_serde_json() {
		let Name = String::from("a\"b\\c\nd");

		let Names = [Name.clone()]
			.into_iter()
			.collect::<bbtree::unsync::BBTreeSet<_>>();

		let Rendered = Fn(&Names, "\n");

		let Parsed: Vec<String> = serde_json::from_str(&Rendered)
			.expect("rendered JSON parses");

		assert_eq!(Parsed, vec![Name]);
	}
}

use serde::Serialize;

use std::io::Write;
