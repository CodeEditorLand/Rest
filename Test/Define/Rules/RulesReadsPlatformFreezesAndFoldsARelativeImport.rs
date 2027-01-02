//! # Test::Define::Rules::RulesReadsPlatformFreezesAndFoldsARelativeImport: `Define::Rules` reads a platform freeze row and `Define::Fn` folds a relative import to its literal

/// `Define::Rules` reads a platform freeze row and `Define::Fn` folds a
/// relative import to its literal.
#[test]
pub fn Fn() {
	let At = Scratch::File::Fn("rest-define-rules", "freeze", "redb");

	let mut Row = Store::Build::Freeze::Type {
		Derivation: "platform.ts".to_string(),

		Digest: String::new(),

		ID: "macos-arm64-desktop/Platform/vs/base/common/platform/isMacintosh"
			.to_string(),

		Key: "isMacintosh".to_string(),

		Kind: "Platform".to_string(),

		Target: "vs/base/common/platform".to_string(),

		Value: "true".to_string(),

		Variant: "macos-arm64-desktop".to_string(),
	};

	Row.Digest = Store::Build::Freeze::Digest_For::Fn(&Row);

	Store::Build::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Rules = Define::Rules::Fn(&At, None).expect("rules");

	assert_eq!(Rules.len(), 1);

	assert_eq!(Rules[0].Source, "base/common/platform.js");

	assert_eq!(Rules[0].Export, "isMacintosh");

	assert_eq!(Rules[0].Literal, "true");

	let Out = Define::Fn::Fn(
		"import { isMacintosh } from \"../../base/common/platform.js\";\nif \
		 (isMacintosh) { Mac(); } else { Other(); }\n",
		"vs/code/browser/window.js",
		&Rules,
	)
	.expect("parses")
	.expect("the freeze rule owns the module");

	assert!(!Out.contains("platform.js"), "{Out}");

	assert!(Out.contains("Mac();"), "{Out}");

	assert!(!Out.contains("Other();"), "{Out}");

	Scratch::Clean::Fn(&At);
}

use LibraryRest::Define;
use TestSupport::Scratch;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
