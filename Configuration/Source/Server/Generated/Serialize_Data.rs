//! # Server::Generated::Serialize_Data: a compact JSON formatter that writes every non-ASCII scalar as its UTF-16 `\uXXXX` escape(s), so the JavaScript and JSON files stay ASCII and decode to the same strings

use std::io;

use serde::Serialize;

/// A compact JSON formatter that writes every non-ASCII scalar as its UTF-16
/// `\uXXXX` escape(s), so the JavaScript and JSON files stay ASCII and decode
/// to the same strings.
struct ASCII;

impl serde_json::ser::Formatter for ASCII {
	fn write_string_fragment<W>(
		&mut self,
		Writer:&mut W,
		Fragment:&str,
	) -> io::Result<()>
	where
		W:?Sized + io::Write,
	{
		for Each in Fragment.chars() {
			if Each.is_ascii() {
				io::Write::write_all(Writer, &[Each as u8])?;
			} else {
				let mut Units = [0u16; 2];

				for Unit in Each.encode_utf16(&mut Units) {
					io::Write::write_fmt(
						Writer,
						format_args!("\\u{:04x}", *Unit),
					)?;
				}
			}
		}

		Ok(())
	}
}

/// Serialise a value as compact ASCII JSON: every non-ASCII scalar is written
/// as its UTF-16 `\uXXXX` escape(s).
pub(crate) fn Fn<T:Serialize + ?Sized>(Value:&T) -> anyhow::Result<String> {
	let mut Bytes:Vec<u8> = Vec::new();

	let mut Serializer =
		serde_json::Serializer::with_formatter(&mut Bytes, ASCII);

	Value.serialize(&mut Serializer)?;

	Ok(String::from_utf8(Bytes)?)
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	/// Non-ASCII scalars are escaped as UTF-16 code units and ASCII stays raw.
	#[test]
	fn NonASCIIIsEscapedAsUTF16() {
		assert_eq!(
			Fn(&vec![String::from("h\u{e9}llo \u{1f600}")])
				.expect("serialise"),
			"[\"h\\u00e9llo \\ud83d\\ude00\"]"
		);
	}
}
