//! # Rest::Test::SurfaceFact::Schema::DeclaredAPICollectorMapsModelAPIToSurfaceRows: declared API contract
//!
//! ## Contract
//!
//! - Overloads of one namespace/name share one declared row keyed by the
//!   qualified name (deduplication invariant: row count equals unique keys).
//! - Row identity is composed from Plane, Mechanism and Key; the signature
//!   names the declared function and its parameters; status is Derived.
//! - Adding another overload of the same key does not add a second row.
//!
//! ## Limits
//!
//! - Pure collector contract over a synthetic schema model; no upstream file.

#[test]
pub fn Fn() {
	let Model = LibraryRest::Schema::Shape::Model::ShapeModelRow {
		Interfaces: Vec::new(),

		Methods: Vec::new(),

		API: vec![
			LibraryRest::Schema::API::SchemaAPI {
				Namespace: String::from("workspace"),

				Name: String::from("openTextDocument"),

				Params: vec![
					LibraryRest::Schema::Shape::API_Param::ShapeAPI_Param {
						Name: String::from("uri"),

						Type: String::from("Uri"),

						Optional: false,
					},
				],

				Returns: String::from("Thenable<TextDocument>"),
			},
			LibraryRest::Schema::API::SchemaAPI {
				Namespace: String::from("workspace"),

				Name: String::from("openTextDocument"),

				Params: vec![
					LibraryRest::Schema::Shape::API_Param::ShapeAPI_Param {
						Name: String::from("uri"),

						Type: String::from("Uri"),

						Optional: false,
					},
					LibraryRest::Schema::Shape::API_Param::ShapeAPI_Param {
						Name: String::from("options"),

						Type: String::from("TextDocumentOptions"),

						Optional: true,
					},
				],

				Returns: String::from("Thenable<TextDocument>"),
			},
		],

		Types: LibraryRest::Schema::Types::SchemaTypes::default(),
	};

	let Rows = LibraryRest::Fact::Surface::VSCodeAPI::Declared::Fn(&Model);

	assert_eq!(Rows.len(), 1, "overloads share one declared key");

	let Row = &Rows[0];

	assert_eq!(Row.Key, "workspace.openTextDocument");

	assert_eq!(Row.ID, format!("{}/{}/{}", Row.Plane, Row.Mechanism, Row.Key));

	assert_eq!(Row.Status, "Derived");

	assert!(!Row.Plane.is_empty());

	assert!(!Row.Mechanism.is_empty());

	assert!(!Row.Derivation.is_empty());

	assert!(!Row.Provider.is_empty());

	assert!(!Row.Source.is_empty());

	assert!(Row.Signature.starts_with("openTextDocument("));

	assert!(Row.Signature.contains("uri: Uri"));

	let mut More = Model;

	More.API.push(LibraryRest::Schema::API::SchemaAPI {
		Namespace: String::from("workspace"),
		Name: String::from("openTextDocument"),
		Params: Vec::new(),
		Returns: String::from("Thenable<TextDocument>"),
	});

	assert_eq!(
		LibraryRest::Fact::Surface::VSCodeAPI::Declared::Fn(&More).len(),
		1
	);
}

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
