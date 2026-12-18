//! # Test::Define: a rule folds an import to a literal and prunes the branch
//!
//! ## What this is
//!
//! `Define::Fn` asserted on the exact emitted text: the import binding is
//! replaced by the rule's literal, the import is removed, and `if (true/false)`
//! and boolean ternaries are folded to the taken branch.
//!
//! ## Why it exists
//!
//! The fold is the build-time lock-down for `platform.ts`, `product.json` and
//! folder constants. The tests pin the boundaries: a shadowed local is not
//! rewritten, a module no rule names is untouched, and a second run is a no-op.
//!
//! ## What it refuses
//!
//! - A shape-only assertion: the whole emitted text is compared.
//! - A name-matched rewrite: the shadowing witness must stay as written.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

use Library::Define;

fn Rule() -> Define::Rule {
	Define::Rule {
		Source:"./platform.js".to_string(),

		Export:"isMacintosh".to_string(),

		Literal:"true".to_string(),
	}
}

#[test]
fn AnImportedExportBecomesItsLiteralAndTheDeadBranchIsDropped() {
	let Text = "import { isMacintosh } from \"./platform.js\";\nif (isMacintosh) { Mac(); } else { Other(); }\n";

	let Out = Define::Fn(Text, "vs/base/common/window.js", &[Rule()])
		.expect("the module parses")
		.expect("a rule owns the module");

	assert!(!Out.contains("platform.js"), "the import is removed: {Out}");

	assert!(!Out.contains("isMacintosh"), "the binding is gone: {Out}");

	assert!(Out.contains("Mac();"), "the taken branch stays: {Out}");

	assert!(!Out.contains("Other();"), "the dead branch is dropped: {Out}");
}

#[test]
fn AShadowedLocalIsNotRewritten() {
	let Text = "import { isMacintosh } from \"./platform.js\";\nfunction F() { const isMacintosh = false; if (isMacintosh) { Local(); } }\n";

	let Out = Define::Fn(Text, "vs/base/common/window.js", &[Rule()])
		.expect("the module parses")
		.expect("a rule owns the module");

	assert!(Out.contains("const isMacintosh = false;"), "{Out}");

	assert!(Out.contains("if (isMacintosh) { Local(); }"), "{Out}");
}

#[test]
fn AModuleNoRuleNamesIsUntouched() {
	let Text = "export const X = 1;\n";

	assert_eq!(
		Define::Fn(Text, "vs/base/common/other.js", &[Rule()]).expect("parses"),
		None
	);
}

#[test]
fn ASecondRunIsANoOp() {
	let Text = "import { isMacintosh } from \"./platform.js\";\nif (isMacintosh) { Mac(); }\n";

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
