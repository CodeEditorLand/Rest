//! # Bundle::Builder::Emit::Whole::Concatenate::Tests: two one-line maps combine with the second source and name shifted, and the generated lines offset

use super::{Chunk, Fn};

fn Make(
	Map: &str,

	Lines: Vec<Option<usize>>,

	Offset: usize,

	Shaken: bool,
) -> Chunk {
	Chunk { Map: Some(Map.to_string()), Lines, Offset, Shaken }
}

/// Two one-line maps combine with the second source and name shifted, and the
/// generated lines offset.
#[test]
fn combines_two_one_line_maps() {
	let First = Make(
		r#"{"version":3,"sources":["a.ts"],"names":["A"],"mappings":"AAAAA"}"#,
		vec![Some(0)],
		0,
		false,
	);

	let Second = Make(
		r#"{"version":3,"sources":["b.ts"],"names":["B"],"mappings":"AAAAA"}"#,
		vec![Some(2)],
		2,
		false,
	);

	let Map = Fn(&[First, Second], "bundle.js").expect("combined map");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["version"], 3);

	assert_eq!(Value["file"], "bundle.js");

	assert_eq!(Value["sources"][0], "a.ts");

	assert_eq!(Value["sources"][1], "b.ts");

	assert_eq!(Value["names"][0], "A");

	assert_eq!(Value["names"][1], "B");

	assert_eq!(Value["mappings"], "AAAAA;;ACAAC");
}

/// A line dropped by `Shake` is omitted: its segments do not appear and the
/// surviving line keeps its mapped generated line.
#[test]
fn shaken_lines_are_omitted() {
	let First = Make(
		r#"{"version":3,"sources":["a.ts"],"mappings":"AAAA"}"#,
		vec![Some(0)],
		0,
		true,
	);

	let Second = Make(
		r#"{"version":3,"sources":["b.ts"],"mappings":"AAAA;AACA"}"#,
		vec![None, Some(1)],
		0,
		true,
	);

	let Map = Fn(&[First, Second], "bundle.js").expect("combined map");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["sources"][0], "a.ts");

	assert_eq!(Value["sources"][1], "b.ts");

	assert_eq!(Value["mappings"], "AAAA;ACCA");
}

/// A chunk's `sourceRoot` is folded into its source names.
#[test]
fn source_root_is_applied_to_sources() {
	let First = Make(
		r#"{"version":3,"sourceRoot":"/src","sources":["a.ts"],"mappings":"AAAA"}"#,
		vec![Some(0)],
		0,
		false,
	);

	let Map = Fn(&[First], "bundle.js").expect("combined map");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["sources"][0], "/src/a.ts");

	assert!(Value.get("sourceRoot").is_none());
}

/// `sourcesContent` stays aligned with `sources` when only one chunk carries
/// content.
#[test]
fn sources_content_stays_aligned() {
	let First = Make(
		r#"{"version":3,"sources":["a.ts"],"mappings":"AAAA"}"#,
		vec![Some(0)],
		0,
		false,
	);

	let Second = Make(
		r#"{"version":3,"sources":["b.ts"],"sourcesContent":["let b = 2;"],"mappings":"AAAA"}"#,
		vec![Some(1)],
		1,
		false,
	);

	let Map = Fn(&[First, Second], "bundle.js").expect("combined map");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["sourcesContent"][0], serde_json::Value::Null);

	assert_eq!(Value["sourcesContent"][1], "let b = 2;");
}

/// Without a usable map no combined map is claimed.
#[test]
fn no_usable_map_returns_none() {
	assert!(Fn(&[], "bundle.js").is_none());

	assert!(
		Fn(
			&[Chunk {
				Map: None,
				Lines: vec![Some(0)],
				Offset: 0,
				Shaken: false
			}],
			"bundle.js"
		)
		.is_none()
	);

	assert!(
		Fn(
			&[Make(
				r#"{"version":2,"sources":["a.ts"],"mappings":"AAAA"}"#,
				vec![Some(0)],
				0,
				false,
			)],
			"bundle.js"
		)
		.is_none()
	);

	assert!(
		Fn(&[Make("not json", vec![Some(0)], 0, false)], "bundle.js").is_none()
	);
}

/// A malformed chunk is skipped while the other chunks still combine.
#[test]
fn malformed_chunk_is_skipped() {
	let Good = Make(
		r#"{"version":3,"sources":["a.ts"],"mappings":"AAAA"}"#,
		vec![Some(0)],
		0,
		false,
	);

	let Bad = Make(
		r#"{"version":3,"sources":["b.ts"],"mappings":"!!!!"}"#,
		vec![Some(1)],
		1,
		false,
	);

	let Map = Fn(&[Good, Bad], "bundle.js").expect("good map survives");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["sources"], serde_json::json!(["a.ts"]));

	assert_eq!(Value["mappings"], "AAAA");
}

/// An unmapped segment survives the shared codec while the mapped segment
/// keeps its shifted source and original position.
#[test]
fn unmapped_segments_survive_the_shared_codec() {
	let First = Make(
		r#"{"version":3,"sources":["a.ts"],"mappings":"AAAA,E"}"#,
		vec![Some(0)],
		0,
		false,
	);

	let Map = Fn(&[First], "bundle.js").expect("combined map");

	let Value: serde_json::Value =
		serde_json::from_str(&Map).expect("map json");

	assert_eq!(Value["mappings"], "AAAA,E");
}
