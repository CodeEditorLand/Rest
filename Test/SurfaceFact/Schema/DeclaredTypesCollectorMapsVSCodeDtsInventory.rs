//! # Rest::Test::SurfaceFact::Schema::DeclaredTypesCollectorMapsVSCodeDtsInventory: declared types contract
//!
//! ## Contract
//!
//! - Interfaces, classes, enums and aliases become declared schema rows keyed
//!   by `vscode.d.ts#<Name>` with Kind interface/class/enum/type respectively.
//! - Row count equals the sum of declared interfaces, classes, enums and
//!   aliases.
//! - Events, namespaces, variables and functions are not emitted as declared
//!   type rows (absence law: no invented rows).
//! - Every row carries the vscode.d.ts module, a non-empty derivation and no
//!   line, members or holes.

#[test]
pub fn Fn() {
	let Types = LibraryRest::Schema::Types::SchemaTypes {
		Interfaces: vec![String::from("TextDocument")],

		Classes: vec![String::from("CancellationTokenSource")],

		Enums: vec![String::from("DiagnosticSeverity")],

		Aliases: vec![String::from("Thenable")],

		Events: vec![String::from("onDidChange")],

		Namespaces: vec![String::from("workspace")],

		Variables: vec![String::from("version")],

		Functions: vec![String::from("someFunction")],
	};

	let Rows = LibraryRest::Fact::Declaration::Schemas::Declared::Fn(&Types);

	assert_eq!(
		Rows.len(),
		Types.Interfaces.len()
			+ Types.Classes.len()
			+ Types.Enums.len()
			+ Types.Aliases.len()
	);

	for (Kind, Names) in [
		("interface", &Types.Interfaces),
		("class", &Types.Classes),
		("enum", &Types.Enums),
		("type", &Types.Aliases),
	] {
		for Name in Names {
			assert!(
				Rows.iter().any(|Each| {
					Each.Kind == Kind
						&& Each.Name == *Name
						&& Each.ID == format!("vscode.d.ts#{Name}")
				}),
				"declared {Kind} {Name} must be emitted"
			);
		}
	}

	for Name in Types
		.Events
		.iter()
		.chain(Types.Namespaces.iter())
		.chain(Types.Variables.iter())
		.chain(Types.Functions.iter())
	{
		assert!(
			!Rows.iter().any(|Each| Each.Name == *Name),
			"non-type declaration {Name} must not become a type row"
		);
	}

	for Row in &Rows {
		assert_eq!(Row.Module, "vscode.d.ts");

		assert!(!Row.Derivation.is_empty());

		assert!(Row.Line.is_none());

		assert!(Row.Members.is_empty());

		assert!(Row.Holes.is_empty());
	}
}

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
