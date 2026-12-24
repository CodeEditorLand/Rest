use oxc_allocator::Allocator;

use oxc_span::SourceType;

use crate::Support::Text::Const as Text;

/// The `vscode.d.ts` inventory serializes with camelCase keys and round-trips.
#[test]
pub fn Fn() {
	let Dts = LibraryRest::Schema::Inventory::Dts::Struct {
		Namespaces:2,

		Declarations:3,

		Members:4,

		Surface:vec![(
			String::from("workspace"),
			String::from("openTextDocument"),
		)],
	};

	let Json = serde_json::to_value(&Dts).expect("dts serializes");

	assert_eq!(Json["namespaces"].as_u64(), Some(2));

	assert_eq!(Json["declarations"].as_u64(), Some(3));

	assert_eq!(Json["members"].as_u64(), Some(4));

	assert_eq!(Json["surface"][0][0].as_str(), Some("workspace"));

	assert_eq!(Json["surface"][0][1].as_str(), Some("openTextDocument"));

	let Back:LibraryRest::Schema::Inventory::Dts::Struct =
		serde_json::from_value(Json).expect("dts deserializes");

	assert_eq!(Back, Dts);
}
