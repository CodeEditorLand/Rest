//! # Server::Generated::Serialize_Data

use std::path::Path;

use crate::Server::Stylesheet;
use crate::Layout;
use crate::NLS;


/// Serialise a JSON text as ASCII: every non-ASCII scalar is written as its
/// UTF-16 `\uXXXX` escape(s), so the JavaScript and JSON files stay ASCII and
/// decode to the same strings.
pub(crate) fn Fn(JSON:&str) -> String {
	let mut Out = String::with_capacity(JSON.len());

	for Each in JSON.chars() {
		if Each.is_ascii() {
			Out.push(Each);
		} else {
			let mut Units = [0u16; 2];

			for Unit in Each.encode_utf16(&mut Units) {
				Out.push_str(&format!("\\u{:04x}", *Unit));
			}
		}
	}

	Out
}
