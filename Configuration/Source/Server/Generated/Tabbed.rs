//! # Server::Generated::Tabbed

use std::path::Path;

use crate::Server::Stylesheet;
use crate::Layout;
use crate::NLS;


/// Serialise a JSON value with tab indentation, the way upstream's
/// `JSON.stringify(value, null, '\t')` writes `nls.metadata.json`.
pub(crate) fn Fn(Value:&serde_json::Value) -> anyhow::Result<String> {
	let mut Bytes:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Serializer =
		serde_json::Serializer::with_formatter(&mut Bytes, Formatter);

	serde::Serialize::serialize(Value, &mut Serializer)?;

	Ok(String::from_utf8(Bytes)?)
}
