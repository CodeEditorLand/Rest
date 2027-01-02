//! # Test::Define::Rewriting::AnExportSpecifierKeepsTheImport: an export specifier of a folded binding keeps the import and returns `Ok(None)`

/// An export specifier of a folded binding keeps the import and returns
/// `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Define::Fn::Fn(
			"import { isWeb } from \"./platform.js\";\nexport { isWeb };\n",
			"vs/base/common/other.js",
			&[Define::Rule::DefineRuleRow {
				Export: "isWeb".to_string(),

				Global: String::new(),

				Literal: "false".to_string(),

				Member: String::new(),

				Object: String::new(),

				Source: "./platform.js".to_string(),
			}]
		)
		.expect("parses"),
		None,
		"the import and the export stay as written"
	);
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
