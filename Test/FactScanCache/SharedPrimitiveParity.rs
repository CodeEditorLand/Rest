//! # Test::FactScanCache::SharedPrimitiveParity: shared primitive keeps Rest's
//! exact key material and record envelope
//!
//! ## Contract
//!
//! - `Cache::Schema` stays `land.fact-cache/1`.
//! - Contribution and symbol keys equal the historical NUL-separated SHA-256
//!   material computed independently here.
//! - The payload codec round-trips both payload shapes (contribution and
//!   symbols) through compact binary bytes and rejects unknown tags, truncation
//!   and trailing bytes as a miss.
//!
//! ## Limits
//!
//! - Pure in-memory values; no filesystem or cache directory is touched.

use LibraryRest::Fact::Scan::Cache;

#[test]
pub fn Fn() {
	let Schema = "land.fact-cache/1";

	assert_eq!(Cache::Schema, Schema);

	let Contribution = Cache::Key::Contribution::Fn(
		"v1", "vs/a.ts", "content", "kinds", "enums",
	);

	let Expected_Contribution = Hosted::Digest::Bytes::Fn(
		format!("{Schema}\0contribution\0v1\0vs/a.ts\0content\0kinds\0enums")
			.as_bytes(),
	);

	assert_eq!(Contribution, Expected_Contribution);

	let Symbols = Cache::Key::Symbols::Fn("v1", "vs/a.ts", "content");

	let Expected_Symbols = Hosted::Digest::Bytes::Fn(
		format!("{Schema}\0symbols\0v1\0vs/a.ts\0content").as_bytes(),
	);

	assert_eq!(Symbols, Expected_Symbols);

	let Record = Cache::Record::Contribution(
		&Contribution,
		"v1",
		"vs/a.ts",
		"content",
		"kinds",
		"enums",
		LibraryRest::Fact::Scan::Partial::Struct::default(),
	);

	let Contribution_Bytes = Cache::Record::Codec::Encode(&Record.Data)
		.expect("contribution encodes");

	let Contribution_Back = Cache::Record::Codec::Decode(&Contribution_Bytes)
		.expect("contribution decodes");

	let Cache::Record::Data::Contribution(Payload) = Contribution_Back else {
		panic!("contribution payload keeps its shape");
	};

	assert_eq!(Payload.Module, "");

	assert_eq!(
		Cache::Record::Codec::Encode(&Cache::Record::Data::Contribution(
			Payload
		))
		.expect("contribution re-encodes"),
		Contribution_Bytes
	);

	let Symbol_Record = Cache::Record::Symbols(
		&Symbols,
		"v1",
		"vs/a.ts",
		"content",
		vec![(String::from("A"), String::from("a"))],
		vec![(String::from("B"), String::from("b"))],
	);

	let Symbol_Bytes = Cache::Record::Codec::Encode(&Symbol_Record.Data)
		.expect("symbols encode");

	let Symbol_Back =
		Cache::Record::Codec::Decode(&Symbol_Bytes).expect("symbols decode");

	let Cache::Record::Data::Symbols { Enums, Consts } = Symbol_Back else {
		panic!("symbols payload keeps its shape");
	};

	assert_eq!(Enums, vec![(String::from("A"), String::from("a"))]);

	assert_eq!(Consts, vec![(String::from("B"), String::from("b"))]);

	assert!(Cache::Record::Codec::Decode(&[]).is_none());

	assert!(Cache::Record::Codec::Decode(&[9]).is_none());

	assert!(
		Cache::Record::Codec::Decode(&Symbol_Bytes[..Symbol_Bytes.len() - 1])
			.is_none()
	);

	let mut Trailing = Symbol_Bytes.clone();

	Trailing.push(0);

	assert!(Cache::Record::Codec::Decode(&Trailing).is_none());
}
