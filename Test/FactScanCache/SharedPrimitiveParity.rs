//! # Test::FactScanCache::SharedPrimitiveParity: shared primitive keeps Rest's
//! exact key material and record envelope
//!
//! ## Contract
//!
//! - `Cache::Schema` stays `land.fact-cache/1`.
//! - Contribution and symbol keys equal the historical NUL-separated SHA-256
//!   material computed independently here.
//! - A contribution record serializes with the historical field order and
//!   `Data` tag/content shape; a symbol record carries empty kinds/enums
//!   digests and the historical `Symbols` shape.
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

	let Partial = LibraryRest::Fact::Scan::Partial::Struct::default();

	let Record = Cache::Record::Contribution(
		&Contribution,

		"v1",

		"vs/a.ts",

		"content",

		"kinds",

		"enums",

		Partial,
	);

	let Text =
		serde_json::to_string(&Record).expect("contribution record encodes");

	assert!(Text.starts_with(&format!(
		"{{\"Schema\":\"{Schema}\",\"Key\":\"{Contribution}\",\"Version\":\"v1\",\
		 \"Relative\":\"vs/a.ts\",\"Content_SHA256\":\"content\",\
		 \"Kinds_SHA256\":\"kinds\",\"Enums_SHA256\":\"enums\",\
		 \"Data\":{{\"Kind\":\"Contribution\",\"Value\":{{"
	)));

	let Symbol_Record = Cache::Record::Symbols(
		&Symbols,

		"v1",

		"vs/a.ts",

		"content",

		vec![(String::from("A"), String::from("a"))],

		vec![(String::from("B"), String::from("b"))],
	);

	let Text =
		serde_json::to_string(&Symbol_Record).expect("symbol record encodes");

	assert!(Text.starts_with(&format!(
		"{{\"Schema\":\"{Schema}\",\"Key\":\"{Symbols}\",\"Version\":\"v1\",\
		 \"Relative\":\"vs/a.ts\",\"Content_SHA256\":\"content\",\
		 \"Kinds_SHA256\":\"\",\"Enums_SHA256\":\"\",\
		 \"Data\":{{\"Kind\":\"Symbols\",\"Value\":{{\"Enums\":[[\"A\",\"a\"]],\
		 \"Consts\":[[\"B\",\"b\"]]}}"
	)));
}
