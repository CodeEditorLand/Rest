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
//! - `Cache::Version::Fn` is the semantic
//!   `<Schema>|<Collector_Version>|<Codec_Version>` composition: a rewritten
//!   scratch file with a new size and modification time (what a rebuilt binary
//!   changes) leaves the version and its keys unchanged, while a collector or
//!   codec bump changes both.
//!
//! ## Limits
//!
//! - Pure in-memory values plus one scratch file under the OS temp directory
//!   (removed before returning); no cache directory is touched.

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

		LibraryRest::Fact::Scan::Partial::ScanPartial::default(),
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

	// Path-keyed index and manifest keys keep their own NUL-separated
	// material; the index key carries an empty content digest because it is
	// looked up before the file is read.
	let Index_Key = Cache::Key::Index::Fn("v1", "vs/a.ts");

	assert_eq!(
		Index_Key,

		Hosted::Digest::Bytes::Fn(
			format!("{Schema}\0index\0v1\0vs/a.ts\0").as_bytes()
		)
	);

	let Manifest_Key = Cache::Key::Index_Manifest::Fn("v1");

	assert_eq!(
		Manifest_Key,

		Hosted::Digest::Bytes::Fn(
			format!("{Schema}\0index-manifest\0v1\0\0").as_bytes()
		)
	);

	// Additive index and manifest payloads round-trip through the compact
	// binary codec without changing the existing contribution/symbol tags.
	let Entry = Cache::Index::Entry {
		Stamp: Hosted::Derivation::Incremental::Stamp {
			Size: 12,

			Modified: 345,

			Modified_Nanos: 0,

			Change: 678,

			Change_Nanos: 0,

			Created: 0,

			Created_Nanos: 0,

			File_ID: 9,

			Volume: 4,

			Attributes: 0o100644,

			Is_File: true,

			Trusted: true,
		},

		Needs_Symbols: true,

		Scanned: true,

		Skipped: false,
	};

	assert!(Entry.Trusted());

	let Index_Record = Cache::Record::Index(
		&Index_Key,

		"v1",

		"vs/a.ts",

		"content",

		Entry.clone(),
	);

	let Index_Bytes = Cache::Record::Codec::Encode(&Index_Record.Data)
		.expect("index encodes");

	let Index_Back =
		Cache::Record::Codec::Decode(&Index_Bytes).expect("index decodes");

	let Cache::Record::Data::Index(Back_Entry) = Index_Back else {
		panic!("index payload keeps its shape");
	};

	assert_eq!(Back_Entry, Entry);

	assert!(
		Cache::Record::Codec::Decode(&Index_Bytes[..Index_Bytes.len() - 1])
			.is_none()
	);

	let Manifest_Record = Cache::Record::Index_Manifest(
		&Manifest_Key,

		"v1",

		vec![String::from("vs/a.ts"), String::from("vs/b.ts")],
	);

	let Manifest_Bytes = Cache::Record::Codec::Encode(&Manifest_Record.Data)
		.expect("manifest encodes");

	let Manifest_Back = Cache::Record::Codec::Decode(&Manifest_Bytes)
		.expect("manifest decodes");

	let Cache::Record::Data::Index_Manifest(Paths) = Manifest_Back else {
		panic!("manifest payload keeps its shape");
	};

	assert_eq!(Paths, vec![String::from("vs/a.ts"), String::from("vs/b.ts")]);

	// Index validation requires the path identity, a non-empty content hash
	// and exactly one coverage flag; the manifest requires its own key and
	// version.
	let (Accepted_Entry, Accepted_Content) = Cache::Record::Into_Index(
		Index_Record.clone(),

		&Index_Key,

		"v1",

		"vs/a.ts",
	)
	.expect("matching index identity is accepted");

	assert_eq!(Accepted_Entry, Entry);

	assert_eq!(Accepted_Content, "content");

	assert!(
		Cache::Record::Into_Index(
			Index_Record.clone(),

			&Index_Key,

			"v1",

			"vs/b.ts",
		)
		.is_none(),

		"another path's index record is rejected"
	);

	assert!(
		Cache::Record::Into_Index(
			Index_Record.clone(),

			&Index_Key,

			"v2",

			"vs/a.ts",
		)
		.is_none()
	);

	let Empty_Hash =
		Cache::Record::Index(&Index_Key, "v1", "vs/a.ts", "", Entry.clone());

	assert!(
		Cache::Record::Into_Index(Empty_Hash, &Index_Key, "v1", "vs/a.ts")
			.is_none(),

		"an index record without a content hash is rejected"
	);

	let Invalid_Coverage = Cache::Record::Index(
		&Index_Key,

		"v1",

		"vs/a.ts",

		"content",

		Cache::Index::Entry { Scanned: false, Skipped: false, ..Entry.clone() },
	);

	assert!(
		Cache::Record::Into_Index(
			Invalid_Coverage,

			&Index_Key,

			"v1",

			"vs/a.ts",
		)
		.is_none(),

		"an index record without exactly one coverage flag is rejected"
	);

	assert_eq!(
		Cache::Record::Into_Index_Manifest(
			Manifest_Record.clone(),

			&Manifest_Key,

			"v1",
		),

		Some(vec![String::from("vs/a.ts"), String::from("vs/b.ts")])
	);

	assert!(
		Cache::Record::Into_Index_Manifest(
			Manifest_Record.clone(),

			&Manifest_Key,

			"v2",
		)
		.is_none()
	);

	assert!(
		Cache::Record::Into_Index_Manifest(Index_Record, &Manifest_Key, "v1",)
			.is_none(),

		"a per-file index record is not a manifest"
	);

	// The cache version is semantic: schema tag, collector version and payload
	// codec version only. Negative control: no executable size/mtime stamp
	// (which used to contain `:`) and no package version is embedded.
	let Version = Cache::Version::Fn();

	assert_eq!(
		Version,

		format!(
			"{}|{}|{}",

			Schema,

			Cache::Collector_Version,

			Cache::Record::Codec::Version
		)
	);

	assert_eq!(Version, Cache::Version::Fn());

	assert_eq!(Version.split('|').count(), 3);

	assert!(
		!Version.contains(':'),

		"the semantic version must not embed an executable size:mtime stamp: {Version}"
	);

	// Negative control: rewriting a scratch file with a new size and
	// modification time leaves the version and the key derived from it
	// unchanged, so a rebuilt Rest binary with unchanged semantics stays warm.
	let Stamp =
		TestSupport::Scratch::File::Fn("land-fact-cache-version", "stamp", "");

	std::fs::write(&Stamp, b"first").expect("write scratch stamp");

	let Before = Cache::Version::Fn();

	let Before_Key = Cache::Key::Contribution::Fn(
		&Before, "vs/a.ts", "content", "kinds", "enums",
	);

	std::fs::write(&Stamp, b"rebuilt binary with a different size")
		.expect("rewrite scratch stamp");

	let After = Cache::Version::Fn();

	let After_Key = Cache::Key::Contribution::Fn(
		&After, "vs/a.ts", "content", "kinds", "enums",
	);

	TestSupport::Scratch::Clean::Fn(&Stamp);

	assert_eq!(Before, After);

	assert_eq!(Before_Key, After_Key);

	// Positive controls: a collector or codec bump changes the version and the
	// key derived from it.
	let Bumped_Collector = Hosted::FactScan::Version::Fn(
		&format!("{}-next", Cache::Collector_Version),

		Cache::Record::Codec::Version,
	);

	let Bumped_Codec = Hosted::FactScan::Version::Fn(
		Cache::Collector_Version,

		&format!("{}-next", Cache::Record::Codec::Version),
	);

	assert_ne!(Version, Bumped_Collector);

	assert_ne!(Version, Bumped_Codec);

	assert_ne!(
		Cache::Key::Contribution::Fn(
			&Version, "vs/a.ts", "content", "kinds", "enums",
		),

		Cache::Key::Contribution::Fn(
			&Bumped_Collector,

			"vs/a.ts",

			"content",

			"kinds",

			"enums",
		)
	);
}
