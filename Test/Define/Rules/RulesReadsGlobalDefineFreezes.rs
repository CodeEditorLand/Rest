//! # Test::Define::Rules::RulesReadsGlobalDefineFreezes: `Define::Rules` reads a global define freeze row into a global rule

/// `Define::Rules` reads a global define freeze row into a global rule.
#[test]
pub fn Fn() {
	let At = Scratch::File::Fn("rest-define-global", "freeze", "redb");

	let mut Row = Store::Build::Freeze::Type {
		Derivation: "test".to_string(),

		Digest: String::new(),

		ID: "macos-arm64-desktop/Define/global/__DEV__".to_string(),

		Key: "__DEV__".to_string(),

		Kind: "Define".to_string(),

		Target: "global".to_string(),

		Value: "true".to_string(),

		Variant: "macos-arm64-desktop".to_string(),
	};

	Row.Digest = Store::Build::Freeze::Digest_For::Fn(&Row);

	Store::Build::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Rules = Define::Rules::Fn(&At, None).expect("rules");

	assert_eq!(Rules.len(), 1);

	assert_eq!(Rules[0].Global, "__DEV__");

	assert_eq!(Rules[0].Literal, "true");

	Scratch::Clean::Fn(&At);
}

use LibraryRest::Define;
use TestSupport::Scratch;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
