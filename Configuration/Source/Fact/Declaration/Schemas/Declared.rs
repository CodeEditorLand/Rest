//! # Fact::Declaration::Schemas::Declared: declared `vscode.d.ts` types as schema rows
//!
//! ## Contract
//!
//! - `Fn(<Types>) -> Vec<Store::Contract::Schema::Type>`: the `vscode.d.ts` declaration
//!   inventory's interfaces, classes, enums and type aliases as `Store::Contract::Schema`
//!   rows with module `vscode.d.ts` and derivation
//!   `oxc:vscode-types-declared`.
//!
//! ## Limits
//!
//! - `Declared` rows carry names only: `Schema::Types` keeps no line, member or
//!   hole data.

use super::Declared_Type;

/// Collect the declared `vscode.d.ts` types from the parsed inventory.
pub fn Fn(
	Types:&crate::Schema::Types::Struct,
) -> Vec<Store::Contract::Schema::Type> {
	let mut Out:Vec<Store::Contract::Schema::Type> = Vec::new();

	let Groups = [
		("interface", &Types.Interfaces),
		("class", &Types.Classes),
		("enum", &Types.Enums),
		("type", &Types.Aliases),
	];

	for (Kind, Names) in Groups {
		for Name in Names {
			Out.push(Declared_Type::Fn(Kind, Name));
		}
	}

	Out
}
