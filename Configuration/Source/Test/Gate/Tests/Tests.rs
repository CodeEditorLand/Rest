//! # Test::Gate::Tests: unit tests for the test-mode gates
//!
//! ## Contract
//!
//! - `Enabled_Is_Off_Unless_Explicitly_Set`: only `1`/`on`/`true`/`yes`
//!   (trimmed, case-insensitive) enable the stage; unset, `0`, `off`, `false`,
//!   `no` and any other value keep every test-stage behaviour off.
//! - `Default_Root_Is_The_Common_Batch`: `Roots::Const` is
//!   `vs/base/test/common` and passes validation; an unset/blank value parses
//!   to that default.
//! - `Unsafe_Or_Non_Test_Roots_Are_Refused`: a root with `..`, an absolute
//!   path, a drive/colon, a backslash, an empty segment or no `test` segment is
//!   refused.
//! - `Selectors_Expand_And_Explicit_Roots_Preserve_Order`: `all` and `unit`
//!   (trimmed, case-insensitive) are recognised only as the whole value and
//!   normalise to `all`; explicit comma-separated roots keep their order and
//!   de-duplicate; mixing a selector with explicit roots is refused.
//! - `Discover_Expands_To_Every_Test_Directory`: every `test` directory with a
//!   file under `vs` is found (including helper-only, fixture-only and
//!   layer-less `sessions/test` directories), nested test directories are
//!   pruned, `node_modules` and tests outside `vs`/a `test` directory are
//!   ignored, and the result is sorted and de-duplicated. `Resolve` expands
//!   `[all]` and returns explicit roots unchanged.
//! - `Product_Test_Fragment_Is_The_Only_One_Lifted`: `Exclude::Fn` keeps
//!   `node_modules` and `.d.ts`, drops `/test/`, and the product list still
//!   carries `/test/`.
//!
//! ## Limits
//!
//! - `Enabled::Fn` and `Roots::Fn` read the process environment; the pure
//!   parsing/discovery leaves they call are unit-tested here.

use std::path::Path;

use super::{Enabled, Exclude, Roots};

fn Write(Root:&Path, Relative:&str, Text:&str) {

	let Path = Root.join(Relative);

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).expect("fixture dir");
	}

	std::fs::write(Path, Text).expect("fixture file");
}

#[test]
fn Enabled_Is_Off_Unless_Explicitly_Set() {

	for Off in ["", "0", "off", "false", "no", "2", "enabled", "trueish"] {
		assert!(
			!Enabled::Parse(Off),

			"LandTestMode={Off:?} must keep test staging off"
		);
	}

	for On in ["1", "on", "true", "yes", " TRUE ", "Yes", "ON"] {
		assert!(
			Enabled::Parse(On),

			"LandTestMode={On:?} must enable test staging"
		);
	}
}

#[test]
fn Default_Root_Is_The_Common_Batch() {

	assert_eq!(Roots::Const, "vs/base/test/common");

	assert!(Roots::Validate(Roots::Const).is_ok());

	assert_eq!(Roots::Parse("").expect("blank default"), vec![Roots::Const]);

	assert_eq!(Roots::Parse("   ").expect("space default"), vec![Roots::Const]);

	assert!(!Roots::Is_Full(&[Roots::Const.to_string()]));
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
		assert!(Roots::Validate(Bad).is_err(), "root {Bad:?} must be refused");
	}

	assert!(Roots::Parse("all,vs/base/test/common").is_err());

	assert!(Roots::Parse("vs/base/common").is_err());
}

#[test]
fn Selectors_Expand_And_Explicit_Roots_Preserve_Order() {

	assert_eq!(Roots::Parse("all").expect("all"), vec![Roots::All]);

	assert_eq!(Roots::Parse("unit").expect("unit"), vec![Roots::All]);

	assert_eq!(
		Roots::Parse("  ALL  ").expect("case-insensitive all"),

		vec![Roots::All]
	);

	assert!(Roots::Is_Full(&[Roots::All.to_string()]));

	assert_eq!(
		Roots::Parse("vs/b/test/common, vs/a/test/node, vs/b/test/common")
			.expect("explicit roots"),

		vec!["vs/b/test/common".to_string(), "vs/a/test/node".to_string()]
	);

	assert!(!Roots::Is_Full(&["vs/a/test/node".to_string()]));
}

#[test]
fn Discover_Expands_To_Every_Test_Directory() {

	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	Write(Root, "src/vs/a/test/common/x.test.ts", "export {};");

	Write(Root, "src/vs/a/test/common/helper.ts", "export {};");

	Write(Root, "src/vs/a/test/common/nested/test/y.test.ts", "export {};");

	Write(Root, "src/vs/a/test/common/node_modules/x.test.ts", "export {};");

	Write(Root, "src/vs/a/test/node/deep/y.test.ts", "export {};");

	Write(Root, "src/vs/b/test/browser/z.test.ts", "export {};");

	Write(Root, "src/vs/helpers/test/common/onlyHelper.ts", "export {};");

	Write(Root, "src/vs/sessions/test/web.test.ts", "export {};");

	Write(Root, "src/vs/fixtures/test/fixtures/data.json", "{}");

	Write(Root, "src/vs/empty/test/.keep", "");

	Write(Root, "src/vs/not-a-test/x.test.ts", "export {};");

	Write(Root, "src/other/test/x.test.ts", "export {};");

	let Source = Root.join("src").to_string_lossy().into_owned();

	let Expected = vec![
		"vs/a/test".to_string(),

		"vs/b/test".to_string(),

		"vs/empty/test".to_string(),

		"vs/fixtures/test".to_string(),

		"vs/helpers/test".to_string(),

		"vs/sessions/test".to_string(),
	];

	let Discovered = Roots::Discover(&Source).expect("discover");

	assert_eq!(Discovered, Expected);

	assert_eq!(
		Roots::Resolve(&Source, &[Roots::All.to_string()])
			.expect("resolve all"),

		Expected
	);

	assert_eq!(
		Roots::Resolve(&Source, &["vs/b/test".to_string()])
			.expect("resolve explicit"),

		vec!["vs/b/test".to_string()]
	);

	assert!(Roots::Discover(&Root.join("missing").to_string_lossy()).is_err());
}

#[test]
fn Product_Test_Fragment_Is_The_Only_One_Lifted() {

	let Exclude = Exclude::Fn();

	assert!(Exclude.contains(&"node_modules"));

	assert!(Exclude.contains(&".d.ts"));

	assert!(!Exclude.contains(&"/test/"));

	assert!(crate::Server::Gate::Exclude::Const.contains(&"/test/"));
}
