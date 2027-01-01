//! # Fact::Scan::Cache::Record::Codec: compact binary payload codec
//!
//! ## Contract
//!
//! - `Encode(<Data>) -> Result<Vec<u8>, String>` writes one explicit payload
//!   tag byte (`0` contribution, `1` symbols, `2` per-file index entry, `3`
//!   indexed-path manifest) followed by the postcard-encoded typed payload: the
//!   collected `Partial::ScanPartial` for a contribution, the `(Enums, Consts)` pair
//!   lists for symbols, the `Index::Entry` for a per-file index entry, or the
//!   path list for the manifest. The tag byte is the initial element of the
//!   one output `Vec` and `postcard::to_extend` appends the payload bytes
//!   directly, so no intermediate payload buffer is allocated or copied; the
//!   result is byte-identical to `[tag] ++ postcard::to_allocvec(payload)`.
//! - `Decode(<Bytes>) -> Option<Data>` accepts only a known tag byte and a
//!   payload that decodes completely; anything else is `None`, a cache miss.
//! - `MUST` never store JSON: the payload is compact binary typed data, and the
//!   tag byte keeps the payload shapes apart without a self-describing format.
//! - `MUST` never panic on decoded bytes: a corrupt or foreign payload is
//!   rejected, not trusted.
//!
//! ## Limits
//!
//! - The payload type (`Data`) is Rest-owned; `Store::Cache::FactScan` stores
//!   the encoded bytes as opaque payload inside its typed record envelope.
//! - Postcard is positional: changing an existing payload tag, field order or
//!   type requires bumping `Codec::Version` (carried in `Cache::Version::Fn`)
//!   so older records miss by key. Adding a new payload tag leaves every
//!   existing payload encoding unchanged, so older binaries reject the new tag
//!   as a miss; changing an existing payload shape (such as the index entry's
//!   metadata `Stamp` fields) bumps `Codec::Version` so old records miss and
//!   the stale generation is pruned.

/// Payload codec version; bump when an existing payload tag, field order or
/// type changes. Adding a new tag is additive and keeps this version; version
/// `2` carries the trusted metadata `Stamp` index entry shape.
pub const Version:&str = "2";

const Contribution_Tag:u8 = 0;

const Symbols_Tag:u8 = 1;

const Index_Tag:u8 = 2;

const Index_Manifest_Tag:u8 = 3;

/// Encode one Rest payload into its compact binary form.
pub fn Encode(Data:&super::Data) -> Result<Vec<u8>, String> {

	match Data {
		super::Data::Contribution(Payload) => {
			postcard::to_extend(Payload, vec![Contribution_Tag]).map_err(
				|Why| format!("cache payload encode contribution: {Why}"),
			)
		},

		super::Data::Symbols { Enums, Consts } => {
			postcard::to_extend(&(Enums, Consts), vec![Symbols_Tag])
				.map_err(|Why| format!("cache payload encode symbols: {Why}"))
		},

		super::Data::Index(Entry) => {
			postcard::to_extend(Entry, vec![Index_Tag])
				.map_err(|Why| format!("cache payload encode index: {Why}"))
		},

		super::Data::Index_Manifest(Paths) => {
			postcard::to_extend(Paths, vec![Index_Manifest_Tag])
				.map_err(|Why| {
					format!("cache payload encode index manifest: {Why}")
				})
		},
	}
}

/// Decode one Rest payload from its compact binary form, or miss.
pub fn Decode(Bytes:&[u8]) -> Option<super::Data> {

	let (Tag, Rest) = Bytes.split_first()?;

	match *Tag {
		Contribution_Tag => {
			let (Payload, Remainder) = postcard::take_from_bytes::<
				crate::Fact::Scan::Partial::ScanPartial,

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

		Index_Tag => {
			let (Entry, Remainder) =
				postcard::take_from_bytes::<super::super::Index::Entry>(Rest)
					.ok()?;

			if !Remainder.is_empty() {
				return None;
			}

			Some(super::Data::Index(Entry))
		},

		Index_Manifest_Tag => {
			let (Paths, Remainder) =
				postcard::take_from_bytes::<Vec<String>>(Rest).ok()?;

			if !Remainder.is_empty() {
				return None;
			}

			Some(super::Data::Index_Manifest(Paths))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::{Decode, Encode};

	#[test]
	fn Encode_Appends_Payload_After_Tag_Without_Intermediate_Buffer() {
		let Symbols = super::super::Data::Symbols {
			Enums:vec![(String::from("A"), String::from("one"))],

			Consts:vec![(String::from("B"), String::from("two"))],
		};

		let Enums = vec![(String::from("A"), String::from("one"))];

		let Consts = vec![(String::from("B"), String::from("two"))];

		let mut Expected = vec![1u8];

		Expected.extend_from_slice(
			&postcard::to_allocvec(&(Enums, Consts)).expect("reference encode"),
		);

		assert_eq!(Encode(&Symbols).expect("encode symbols"), Expected);

		assert_eq!(
			Encode(&Decode(&Expected).expect("decode symbols"))
				.expect("re-encode symbols"),

			Expected
		);
	}

	#[test]
	fn Large_Index_Manifest_Roundtrips_And_Reencodes_Identically() {
		let Paths:Vec<String> = (0..20_000)
			.map(|Index| format!("src/vs/module/{Index}.ts"))
			.collect();

		let Data = super::super::Data::Index_Manifest(Paths);

		let Encoded = Encode(&Data).expect("encode manifest");

		let Paths_Ref = match &Data {
			super::super::Data::Index_Manifest(Paths) => Paths,

			_ => unreachable!(),
		};

		let mut Reference = vec![3u8];

		Reference.extend_from_slice(
			&postcard::to_allocvec(Paths_Ref).expect("reference encode"),
		);

		assert_eq!(Encoded, Reference);

		let Decoded = Decode(&Encoded).expect("decode manifest");

		let super::super::Data::Index_Manifest(Back) = &Decoded else {
			panic!("manifest tag");
		};

		assert_eq!(Back.len(), 20_000);

		assert_eq!(Back[19_999], "src/vs/module/19999.ts");

		assert_eq!(Encode(&Decoded).expect("re-encode"), Encoded);

		assert!(Decode(&Encoded[..Encoded.len() - 1]).is_none());
	}
}
