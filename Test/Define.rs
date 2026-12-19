//! # Test::Define: a rule folds an import to a literal and prunes the branch
//!
//! ## Contract
//!
//! - Suite over `Define::Fn(<Text>, <Module>, &[Rule]) -> Result<Option<String>, _>`:
//!   an imported export or a member/global rule is replaced by its literal,
//!   the dead branch is dropped, an object shorthand becomes a keyed property,
//!   a false `if` without `else` becomes `;`, and a shadowed local or a module
//!   no rule names is left alone.
//! - Suite over `Define::Rules(<Path>, <Variant>)`: reads freeze rows from a
//!   redb store into rules scoped to the requested variant.
//! - `MUST NOT` rewrite a shadowed local or an export specifier (mechanism:
//!   scope-aware AST walk and the kept-import rule).
//! - Refuses a second run as `Ok(None)` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Fixtures are synthetic freeze rows written to temporary redb files named
//!   by process id and removed at the end.
//! - Most assertions compare emitted fragments with `contains`, not the whole
//!   output text.
//!
//! Because: the fold locks build-time platform, product and folder constants
//! into the emitted module.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Rest::Define;

/// A rule folding `isMacintosh` from `./platform.js` to `true`.
fn Rule() -> Define::Rule {
	Define::Rule {
		Export:"isMacintosh".to_string(),

		Global:String::new(),

		Literal:"true".to_string(),

		Member:String::new(),

		Object:String::new(),

		Source:"./platform.js".to_string(),
	}
}

/// An imported export becomes its literal, its import is removed and the dead
/// branch is dropped.
#[test]
fn AnImportedExportBecomesItsLiteralAndTheDeadBranchIsDropped() {
	let Text = "import { isMacintosh } from \"./platform.js\";\nif \
	            (isMacintosh) { Mac(); } else { Other(); }\n";

	let Out = Define::Fn(Text, "vs/base/common/window.js", &[Rule()])
		.expect("the module parses")
		.expect("a rule owns the module");

	assert!(!Out.contains("platform.js"), "the import is removed: {Out}");

	assert!(!Out.contains("isMacintosh"), "the binding is gone: {Out}");

	assert!(Out.contains("Mac();"), "the taken branch stays: {Out}");

	assert!(!Out.contains("Other();"), "the dead branch is dropped: {Out}");
}

/// A local binding that shadows a rule name is not rewritten.
#[test]
fn AShadowedLocalIsNotRewritten() {
	let Text = "import { isMacintosh } from \"./platform.js\";\nfunction F() \
	            { const isMacintosh = false; if (isMacintosh) { Local(); } }\n";

	let Out = Define::Fn(Text, "vs/base/common/window.js", &[Rule()])
		.expect("the module parses")
		.expect("a rule owns the module");

	assert!(Out.contains("const isMacintosh = false;"), "{Out}");

	assert!(Out.contains("if (isMacintosh) { Local(); }"), "{Out}");
}

/// A module no rule names returns `Ok(None)`.
#[test]
fn AModuleNoRuleNamesIsUntouched() {
	let Text = "export const X = 1;\n";

	assert_eq!(
		Define::Fn(Text, "vs/base/common/other.js", &[Rule()]).expect("parses"),
		None
	);
}

/// Applying the same rule to already folded text returns `Ok(None)`.
#[test]
fn ASecondRunIsANoOp() {
	let Text = "import { isMacintosh } from \"./platform.js\";\nif \
	            (isMacintosh) { Mac(); }\n";

	let First = Define::Fn(Text, "vs/base/common/window.js", &[Rule()])
		.expect("parses")
		.expect("rewritten");

	assert_eq!(
		Define::Fn(&First, "vs/base/common/window.js", &[Rule()])
			.expect("parses"),
		None,
		"a second run finds nothing to fold"
	);
}

/// `Define::Rules` reads a platform freeze row and `Define::Fn` folds a
/// relative import to its literal.
#[test]
fn RulesReadsPlatformFreezesAndFoldsARelativeImport() {
	let At = std::env::temp_dir()
		.join(format!("rest-define-rules-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let mut Row = Store::Freeze::Type {
		Derivation:"platform.ts".to_string(),

		Digest:String::new(),

		Id:"macos-arm64-desktop/Platform/vs/base/common/platform/isMacintosh"
			.to_string(),

		Key:"isMacintosh".to_string(),

		Kind:"Platform".to_string(),

		Target:"vs/base/common/platform".to_string(),

		Value:"true".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Row.Digest = Store::Freeze::Digest_For(&Row);

	Store::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Rules = Define::Rules(&At, None).expect("rules");

	assert_eq!(Rules.len(), 1);

	assert_eq!(Rules[0].Source, "base/common/platform.js");

	assert_eq!(Rules[0].Export, "isMacintosh");

	assert_eq!(Rules[0].Literal, "true");

	let Text = "import { isMacintosh } from \
	            \"../../base/common/platform.js\";\nif (isMacintosh) { Mac(); \
	            } else { Other(); }\n";

	let Out = Define::Fn(Text, "vs/code/browser/window.js", &Rules)
		.expect("parses")
		.expect("the freeze rule owns the module");

	assert!(!Out.contains("platform.js"), "{Out}");

	assert!(Out.contains("Mac();"), "{Out}");

	assert!(!Out.contains("Other();"), "{Out}");

	let _ = std::fs::remove_file(&At);
}

/// `Define::Rules` reads a product freeze row into default, receiver and
/// parameter rules and `Define::Fn` folds a member read.
#[test]
fn RulesReadsProductFreezesAndFoldsAMemberRead() {
	let At = std::env::temp_dir()
		.join(format!("rest-define-product-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let mut Row = Store::Freeze::Type {
		Derivation:"Element/Sky/Public/product.json".to_string(),

		Digest:String::new(),

		Id:"macos-arm64-desktop/Product/product/dataFolderName".to_string(),

		Key:"dataFolderName".to_string(),

		Kind:"Product".to_string(),

		Target:"product".to_string(),

		Value:"\".fiddee\"".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Row.Digest = Store::Freeze::Digest_For(&Row);

	Store::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Rules = Define::Rules(&At, None).expect("rules");

	assert_eq!(Rules.len(), 3);

	let Member =
		Rules.iter().find(|Each| Each.Object.is_empty()).expect("member rule");

	assert_eq!(Member.Export, "default");

	assert_eq!(Member.Member, "dataFolderName");

	let Receiver = Rules
		.iter()
		.find(|Each| Each.Object == "this.productService")
		.expect("receiver rule");

	assert_eq!(Receiver.Member, "dataFolderName");

	let Parameter = Rules
		.iter()
		.find(|Each| Each.Object == "productService")
		.expect("parameter rule");

	assert_eq!(Parameter.Member, "dataFolderName");

	let Text = "import product from \
	            \"../../product/common/product.js\";\nconst Dir = \
	            product.dataFolderName;\n";

	let Out = Define::Fn(
		Text,
		"vs/platform/environment/common/environmentService.js",
		&Rules,
	)
	.expect("parses")
	.expect("the product rule owns the module");

	assert!(!Out.contains("product.dataFolderName"), "{Out}");

	assert!(Out.contains("const Dir = \".fiddee\";"), "{Out}");

	assert!(!Out.contains("product/common/product.js"), "{Out}");

	let _ = std::fs::remove_file(&At);
}

/// A folded object shorthand becomes an explicit keyed property.
#[test]
fn AnObjectShorthandBecomesAKeyedProperty() {
	let Text = "import { isWeb, isMobile } from \"./platform.js\";\nconst \
	            Flags = { isWeb, isMobile };\n";

	let Rules = [
		Define::Rule {
			Export:"isWeb".to_string(),

			Global:String::new(),

			Literal:"false".to_string(),

			Member:String::new(),

			Object:String::new(),

			Source:"./platform.js".to_string(),
		},
		Define::Rule {
			Export:"isMobile".to_string(),

			Global:String::new(),

			Literal:"false".to_string(),

			Member:String::new(),

			Object:String::new(),

			Source:"./platform.js".to_string(),
		},
	];

	let Out =
		Define::Fn(Text, "vs/sessions/browser/workbenchFactory.js", &Rules)
			.expect("parses")
			.expect("the rules own the module");

	assert!(Out.contains("{ isWeb: false, isMobile: false }"), "{Out}");

	assert!(!Out.contains("platform.js"), "{Out}");
}

/// A false `else if` without an `else` becomes an empty statement.
#[test]
fn AFalseIfWithoutElseBecomesAnEmptyStatement() {
	let Text = "import { isWeb } from \"./platform.js\";\nif (a) { A(); } \
	            else if (isWeb) { B(); }\n";

	let Rules = [Define::Rule {
		Export:"isWeb".to_string(),

		Global:String::new(),

		Literal:"false".to_string(),

		Member:String::new(),

		Object:String::new(),

		Source:"./platform.js".to_string(),
	}];

	let Out = Define::Fn(
		Text,
		"vs/workbench/browser/parts/titlebar/titlebarPart.js",
		&Rules,
	)
	.expect("parses")
	.expect("the rule owns the module");

	assert!(Out.contains("else ;"), "{Out}");

	assert!(!Out.contains("B();"), "{Out}");
}

/// An export specifier of a folded binding keeps the import and returns
/// `Ok(None)`.
#[test]
fn AnExportSpecifierKeepsTheImport() {
	let Text = "import { isWeb } from \"./platform.js\";\nexport { isWeb };\n";

	let Rules = [Define::Rule {
		Export:"isWeb".to_string(),

		Global:String::new(),

		Literal:"false".to_string(),

		Member:String::new(),

		Object:String::new(),

		Source:"./platform.js".to_string(),
	}];

	assert_eq!(
		Define::Fn(Text, "vs/base/common/other.js", &Rules).expect("parses"),
		None,
		"the import and the export stay as written"
	);
}

/// A receiver rule folds `this.productService.<Member>` to its literal.
#[test]
fn AThisProductServiceReadBecomesItsLiteral() {
	let Text =
		"class C { m() { return this.productService.dataFolderName; } }\n";

	let Rules = [Define::Rule {
		Export:String::new(),

		Global:String::new(),

		Literal:"\".fiddee\"".to_string(),

		Member:"dataFolderName".to_string(),

		Object:"this.productService".to_string(),

		Source:String::new(),
	}];

	let Out = Define::Fn(
		Text,
		"vs/platform/environment/common/environmentService.js",
		&Rules,
	)
	.expect("parses")
	.expect("the receiver rule owns the module");

	assert!(Out.contains("return \".fiddee\";"), "{Out}");

	assert!(!Out.contains("this.productService.dataFolderName"), "{Out}");
}

/// A parameter rule folds a bare `productService.<Member>` read to its
/// literal.
#[test]
fn ABareProductServiceReadBecomesItsLiteral() {
	let Text = "class C { constructor(productService) { this.dir = \
	            productService.dataFolderName; } }\n";

	let Rules = [Define::Rule {
		Export:String::new(),

		Global:String::new(),

		Literal:"\".fiddee\"".to_string(),

		Member:"dataFolderName".to_string(),

		Object:"productService".to_string(),

		Source:String::new(),
	}];

	let Out = Define::Fn(
		Text,
		"vs/platform/environment/common/environmentService.js",
		&Rules,
	)
	.expect("parses")
	.expect("the parameter rule owns the module");

	assert!(Out.contains("this.dir = \".fiddee\";"), "{Out}");

	assert!(!Out.contains("productService.dataFolderName"), "{Out}");
}

/// A global rule folding `<Name>` to `<Literal>`.
fn GlobalRule(Name:&str, Literal:&str) -> Define::Rule {
	Define::Rule {
		Export:String::new(),

		Global:Name.to_string(),

		Literal:Literal.to_string(),

		Member:String::new(),

		Object:String::new(),

		Source:String::new(),
	}
}

/// A global rule folds a negated branch and leaves a shadowed local and its
/// branch unchanged.
#[test]
fn AGlobalRuleFoldsANegatedBranchAndAShadowedLocalStays() {
	let Text = "if (!__DEV__) { Debug(); }\nfunction F() { const __DEV__ = \
	            false; if (!__DEV__) { Local(); } }\n";

	let Rules = [GlobalRule("__DEV__", "true")];

	let Out = Define::Fn(Text, "vs/base/common/foo.js", &Rules)
		.expect("parses")
		.expect("the global rule owns the module");

	assert!(!Out.contains("Debug();"), "dead branch dropped: {Out}");

	assert!(
		Out.contains("const __DEV__ = false;"),
		"shadowed local kept: {Out}"
	);

	assert!(
		Out.contains("if (!__DEV__) { Local(); }"),
		"shadowed branch kept: {Out}"
	);
}

/// A global `||` condition and a string equality fold to their taken
/// branches.
#[test]
fn AGlobalOrAndAStringEqualityFoldTheirBranches() {
	let Text = "function F() { if (!__PostHogEnabled__ || !__DEV__) { return; \
	            } }\nif (Tier === \"Node\") { Node(); } else { Mountain(); }\n";

	let Rules = [
		GlobalRule("__PostHogEnabled__", "true"),
		GlobalRule("__DEV__", "false"),
		GlobalRule("Tier", "\"Node\""),
	];

	let Out = Define::Fn(Text, "vs/base/common/foo.js", &Rules)
		.expect("parses")
		.expect("the global rules own the module");

	assert!(Out.contains("return;"), "taken branch kept: {Out}");

	assert!(!Out.contains("if ("), "both conditions folded: {Out}");

	assert!(Out.contains("Node();"), "taken branch kept: {Out}");

	assert!(!Out.contains("Mountain();"), "dead branch dropped: {Out}");
}

/// `Define::Rules` reads a global define freeze row into a global rule.
#[test]
fn RulesReadsGlobalDefineFreezes() {
	let At = std::env::temp_dir()
		.join(format!("rest-define-global-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let mut Row = Store::Freeze::Type {
		Derivation:"test".to_string(),

		Digest:String::new(),

		Id:"macos-arm64-desktop/Define/global/__DEV__".to_string(),

		Key:"__DEV__".to_string(),

		Kind:"Define".to_string(),

		Target:"global".to_string(),

		Value:"true".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Row.Digest = Store::Freeze::Digest_For(&Row);

	Store::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Rules = Define::Rules(&At, None).expect("rules");

	assert_eq!(Rules.len(), 1);

	assert_eq!(Rules[0].Global, "__DEV__");

	assert_eq!(Rules[0].Literal, "true");

	let _ = std::fs::remove_file(&At);
}

/// `Define::Rules` with a variant returns only that variant's rows; without
/// one it returns all rows.
#[test]
fn RulesAreScopedToTheRequestedVariant() {
	let At = std::env::temp_dir()
		.join(format!("rest-define-variant-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let mut First = Store::Freeze::Type {
		Derivation:"test".to_string(),

		Digest:String::new(),

		Id:"v1/Define/global/__DEV__".to_string(),

		Key:"__DEV__".to_string(),

		Kind:"Define".to_string(),

		Target:"global".to_string(),

		Value:"true".to_string(),

		Variant:"v1".to_string(),
	};

	First.Digest = Store::Freeze::Digest_For(&First);

	let mut Second = Store::Freeze::Type {
		Derivation:"test".to_string(),

		Digest:String::new(),

		Id:"v2/Define/global/__DEV__".to_string(),

		Key:"__DEV__".to_string(),

		Kind:"Define".to_string(),

		Target:"global".to_string(),

		Value:"false".to_string(),

		Variant:"v2".to_string(),
	};

	Second.Digest = Store::Freeze::Digest_For(&Second);

	Store::Freeze::Write(&At, &[First, Second]).expect("write freezes");

	let Scoped = Define::Rules(&At, Some("v1")).expect("scoped rules");

	assert_eq!(Scoped.len(), 1);

	assert_eq!(Scoped[0].Literal, "true");

	let All = Define::Rules(&At, None).expect("all rules");

	assert_eq!(All.len(), 2);

	let _ = std::fs::remove_file(&At);
}
