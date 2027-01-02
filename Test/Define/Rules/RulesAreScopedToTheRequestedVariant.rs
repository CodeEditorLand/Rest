//! # Test::Define::Rules::RulesAreScopedToTheRequestedVariant: `Define::Rules` with a variant returns only that variant's rows; without one it returns all rows

/// `Define::Rules` with a variant returns only that variant's rows; without
/// one it returns all rows.
#[test]
pub fn Fn() {
	let At = Scratch::File::Fn("rest-define-variant", "freeze", "redb");

	let mut First = Store::Build::Freeze::Type {
		Derivation: "test".to_string(),

		Digest: String::new(),

		ID: "v1/Define/global/__DEV__".to_string(),

		Key: "__DEV__".to_string(),

		Kind: "Define".to_string(),

		Target: "global".to_string(),

		Value: "true".to_string(),

		Variant: "v1".to_string(),
	};

	First.Digest = Store::Build::Freeze::Digest_For::Fn(&First);

	let mut Second = Store::Build::Freeze::Type {
		Derivation: "test".to_string(),

		Digest: String::new(),

		ID: "v2/Define/global/__DEV__".to_string(),

		Key: "__DEV__".to_string(),

		Kind: "Define".to_string(),

		Target: "global".to_string(),

		Value: "false".to_string(),

		Variant: "v2".to_string(),
	};

	Second.Digest = Store::Build::Freeze::Digest_For::Fn(&Second);

	Store::Build::Freeze::Write(&At, &[First, Second]).expect("write freezes");

	let Scoped = Define::Rules::Fn(&At, Some("v1")).expect("scoped rules");

	assert_eq!(Scoped.len(), 1);

	assert_eq!(Scoped[0].Literal, "true");

	assert_eq!(Define::Rules::Fn(&At, None).expect("all rules").len(), 2);

	Scratch::Clean::Fn(&At);
}

use LibraryRest::Define;
use TestSupport::Scratch;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
