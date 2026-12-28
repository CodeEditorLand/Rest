/// Declared `vscode.d.ts` names become declared schema rows.
#[test]
pub fn Fn() {

	let Types = LibraryRest::Schema::Types::Struct {
		Interfaces:vec![String::from("TextDocument")],

		Classes:vec![String::from("CancellationTokenSource")],

		Enums:vec![String::from("DiagnosticSeverity")],

		Aliases:vec![String::from("Thenable")],

		Events:vec![String::from("onDidChange")],

		Namespaces:vec![String::from("workspace")],

		Variables:vec![String::from("version")],

		Functions:vec![String::from("someFunction")],
	};

	let Rows = LibraryRest::Fact::Declaration::Schemas::Declared::Fn(&Types);

	let IDs:Vec<&str> = Rows.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(
		IDs,

		vec![
			"vscode.d.ts#TextDocument",

			"vscode.d.ts#CancellationTokenSource",

			"vscode.d.ts#DiagnosticSeverity",

			"vscode.d.ts#Thenable",
		]
	);

	assert!(Rows.iter().any(|Each| {
		Each.Kind == "interface" && Each.Name == "TextDocument"
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Kind == "class" && Each.Name == "CancellationTokenSource"
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Kind == "enum" && Each.Name == "DiagnosticSeverity"
	}));

	assert!(
		Rows.iter().any(|Each| Each.Kind == "type" && Each.Name == "Thenable")
	);

	for Row in &Rows {
		assert_eq!(Row.Module, "vscode.d.ts");

		assert_eq!(Row.Derivation, "oxc:vscode-types-declared");

		assert!(Row.Line.is_none());

		assert!(Row.Members.is_empty());

		assert!(Row.Holes.is_empty());
	}
}

use oxc_allocator::Allocator;

use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
