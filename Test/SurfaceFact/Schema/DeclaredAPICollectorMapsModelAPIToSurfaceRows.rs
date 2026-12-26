/// Declared API functions from a schema model become declared surface rows.
#[test]
pub fn Fn() {

	let Model = LibraryRest::Schema::Shape::Model::Struct {
		Interfaces:Vec::new(),

		Methods:Vec::new(),

		API:vec![
			LibraryRest::Schema::API::Struct {
				Namespace:String::from("workspace"),

				Name:String::from("openTextDocument"),

				Params:vec![LibraryRest::Schema::Shape::API_Param::Struct {
					Name:String::from("uri"),

					Type:String::from("Uri"),

					Optional:false,
				}],

				Returns:String::from("Thenable<TextDocument>"),
			},

			LibraryRest::Schema::API::Struct {
				Namespace:String::from("workspace"),

				Name:String::from("openTextDocument"),

				Params:vec![
					LibraryRest::Schema::Shape::API_Param::Struct {
						Name:String::from("uri"),

						Type:String::from("Uri"),

						Optional:false,
					},

					LibraryRest::Schema::Shape::API_Param::Struct {
						Name:String::from("options"),

						Type:String::from("TextDocumentOptions"),

						Optional:true,
					},
				],

				Returns:String::from("Thenable<TextDocument>"),
			},
		],

		Types:LibraryRest::Schema::Types::Struct::default(),
	};

	let Rows = LibraryRest::Fact::Surface::VSCodeAPI::Declared::Fn(&Model);

	assert_eq!(Rows.len(), 1, "overloads share one declared key");

	let Row = &Rows[0];

	assert_eq!(Row.ID, "RendererExtHost/vscode-api/workspace.openTextDocument");

	assert_eq!(Row.Key, "workspace.openTextDocument");

	assert_eq!(Row.Plane, "RendererExtHost");

	assert_eq!(Row.Mechanism, "vscode-api");

	assert_eq!(Row.Derivation, "oxc:vscode-declared");

	assert_eq!(Row.Provider, "Unknown");

	assert_eq!(Row.Status, "Derived");

	assert_eq!(Row.Source, "vscode.d.ts");

	assert_eq!(
		Row.Signature,

		"openTextDocument(uri: Uri): Thenable<TextDocument>"
	);
}

use oxc_allocator::Allocator;

use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
