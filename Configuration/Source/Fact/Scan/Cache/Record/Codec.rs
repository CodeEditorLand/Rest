//! # Fact::Scan::Cache::Record::Codec: compact binary payload codec
//!
//! ## Contract
//!
//! - `Encode(<Data>) -> Result<Vec<u8>, String>` writes one explicit payload
//!   tag byte (`0` contribution, `1` symbols) followed by the postcard-encoded
//!   typed payload: the collected `Partial::Struct` for a contribution, or the
//!   `(Enums, Consts)` pair lists for symbols.
//! - `Decode(<Bytes>) -> Option<Data>` accepts only a known tag byte and a
//!   payload that decodes completely; anything else is `None`, a cache miss.
//! - `MUST` never store JSON: the payload is compact binary typed data, and the
//!   tag byte keeps the two payload shapes apart without a self-describing
//!   format.
//! - `MUST` never panic on decoded bytes: a corrupt or foreign payload is
//!   rejected, not trusted.
//!
//! ## Limits
//!
//! - The payload type (`Data`) is Rest-owned; `Store::Cache::FactScan` stores
//!   the encoded bytes as opaque payload inside its typed record envelope.
//! - Postcard is positional: changing a payload field order or type requires
//!   bumping `Cache::Collector_Version` so older records miss by key.

const Contribution_Tag:u8 = 0;

const Symbols_Tag:u8 = 1;

/// Encode one Rest payload into its compact binary form.
pub fn Encode(Data:&super::Data) -> Result<Vec<u8>, String> {
	let mut Out:Vec<u8> = Vec::new();

	match Data {
		super::Data::Contribution(Payload) => {
			Out.push(Contribution_Tag);

			let Bytes = postcard::to_allocvec(Payload).map_err(|Why| {
				format!("cache payload encode contribution: {Why}")
			})?;

			Out.extend_from_slice(&Bytes);
		},

		super::Data::Symbols { Enums, Consts } => {
			Out.push(Symbols_Tag);

			let Bytes =
				postcard::to_allocvec(&(Enums, Consts)).map_err(|Why| {
					format!("cache payload encode symbols: {Why}")
				})?;

			Out.extend_from_slice(&Bytes);
		},
	}

	Ok(Out)
}

/// Decode one Rest payload from its compact binary form, or miss.
pub fn Decode(Bytes:&[u8]) -> Option<super::Data> {
	let (Tag, Rest) = Bytes.split_first()?;

	match *Tag {
		Contribution_Tag => {
			let (Payload, Remainder) = postcard::take_from_bytes::<
				crate::Fact::Scan::Partial::Struct,
			>(Rest)
			.ok()?;

			if !Remainder.is_empty() {
				return None;
			}

			Some(super::Data::Contribution(Payload))
		},

		Symbols_Tag => {
			let ((Enums, Consts), Remainder) = postcard::take_from_bytes::<(
				Vec<(String, String)>,
				Vec<(String, String)>,
			)>(Rest)
			.ok()?;

			if !Remainder.is_empty() {
				return None;
			}

			Some(super::Data::Symbols { Enums, Consts })
		},

		_ => None,
	}
}
