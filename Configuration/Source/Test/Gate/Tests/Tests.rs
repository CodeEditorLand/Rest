//! # Test::Gate::Tests: unit tests for the test-mode gates
//!
//! ## Contract
//!
//! - `Default_Root_Is_The_Common_Batch`: `Roots::Const` is
//!   `vs/base/test/common` and passes validation.
//! - `Unsafe_Or_Non_Test_Roots_Are_Refused`: a root with `..`, an absolute
//!   path, a drive/colon, a backslash, an empty segment or no `test` segment
//!   is refused.
//! - `Product_Test_Fragment_Is_The_Only_One_Lifted`: `Exclude::Fn` keeps
//!   `node_modules` and `.d.ts`, drops `/test/`, and the product list still
//!   carries `/test/`.
//!
//! ## Limits
//!
//! - `Enabled::Fn` and `Roots::Fn` read the process environment and are not
//!   unit-tested here; the pure validation and exclusion leaves are.

use super::{Exclude, Roots};

#[test]
fn Default_Root_Is_The_Common_Batch() {
	assert_eq!(Roots::Const, "vs/base/test/common");

	assert!(Roots::Validate(Roots::Const).is_ok());
}

#[test]
fn Unsafe_Or_Non_Test_Roots_Are_Refused() {
	for Bad in [
		"../src",
		"vs/base/common",
		"vs/../base/test/common",
		"/vs/base/test/common",
		"vs/base/test/common/../x",
		"C:/x/test",
		"vs\\base\\test",
		"vs/base/test/common/",
	] {
		assert!(
			Roots::Validate(Bad).is_err(),
			"root {Bad:?} must be refused"
		);
	}
}

#[test]
fn Product_Test_Fragment_Is_The_Only_One_Lifted() {
	let Exclude = Exclude::Fn();

	assert!(Exclude.contains(&"node_modules"));

	assert!(Exclude.contains(&".d.ts"));

	assert!(!Exclude.contains(&"/test/"));

	assert!(crate::Server::Gate::Exclude::Const.contains(&"/test/"));
}
