//! # Rest::Test::SurfaceFact::Schema::DtsInventorySerializesWithCamelCaseKeysAndRoundTrips: inventory wire contract
//!
//! ## Contract
//!
//! - The Dts inventory serializes with camelCase wire keys (`namespaces`,
//!   `declarations`, `members`, `surface`) carrying the typed values.
//! - Every `surface` row serializes as a typed member object with `namespace`,
//!   `name`, `kind` and `documentation` keys.
//! - The serialized value round-trips back to an equal inventory value.
//!
//! ## Limits
//!
//! - Pure serde contract; no upstream file scan and no literal count pin.

#[test]
pub fn Fn() {

	let Dts = LibraryRest::Schema::Inventory::Dts::InventoryDts {
		Namespaces: 7,

		Declarations: 11,

		Members: 13,

		Surface: vec![LibraryRest::Schema::Inventory::Dts::SurfaceMember {
			Namespace: String::from("workspace"),

			Name: String::from("openTextDocument"),

			Kind: String::from("function"),

			Documentation: String::from("/** Opens a document. */"),
		}],
	};

	let JSON = serde_json::to_value(&Dts).expect("dts serializes");

	assert_eq!(JSON["namespaces"].as_u64(), Some(7));

	assert_eq!(JSON["declarations"].as_u64(), Some(11));

	assert_eq!(JSON["members"].as_u64(), Some(13));

	assert_eq!(JSON["surface"][0]["namespace"].as_str(), Some("workspace"));

	assert_eq!(JSON["surface"][0]["name"].as_str(), Some("openTextDocument"));

	assert_eq!(JSON["surface"][0]["kind"].as_str(), Some("function"));

	assert_eq!(
		JSON["surface"][0]["documentation"].as_str(),

		Some("/** Opens a document. */")
	);

	let Back: LibraryRest::Schema::Inventory::Dts::InventoryDts =
		serde_json::from_value(JSON).expect("dts deserializes");

	assert_eq!(Back, Dts);
}

use oxc_allocator::Allocator;

use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
