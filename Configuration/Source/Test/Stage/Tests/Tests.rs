//! # Test::Stage::Tests: unit tests for the test-stage leaves
//!
//! ## Contract
//!
//! - `Layer_Is_Read_After_The_First_Test_Segment`: `common`, `browser`, `node`
//!   and `electron*` map to their layers; a module without a `test` segment or
//!   with an unknown layer is `unknown`.
//! - `Harness_Files_Are_The_Staged_Set`: `Harness::Files` lists exactly
//!   `harness.html`, `runner.js`, `bridge.js` and `assert.js`; the README and
//!   the self-test are not staged.
//!
//! ## Limits
//!
//! - `Harness::Fn` and `Manifest::Fn` touch the filesystem and are exercised
//!   by a `LandTestMode` build and the harness `selftest.mjs`; only the pure
//!   leaves are unit-tested here.

use super::{Harness, Layer};

#[test]
fn Layer_Is_Read_After_The_First_Test_Segment() {
	assert_eq!(Layer::Fn("vs/base/test/common/strings.test"), "common");

	assert_eq!(Layer::Fn("vs/base/test/browser/dom.test"), "browser");

	assert_eq!(Layer::Fn("vs/base/test/node/fs.test"), "node");

	assert_eq!(
		Layer::Fn("vs/workbench/test/electron-main/x.test"),
		"electron"
	);

	assert_eq!(Layer::Fn("vs/base/common/strings.test"), "unknown");

	assert_eq!(Layer::Fn("vs/base/test/other/x.test"), "unknown");
}

#[test]
fn Harness_Files_Are_The_Staged_Set() {
	assert_eq!(
		Harness::Files,
		&["harness.html", "runner.js", "bridge.js", "assert.js"][..]
	);
}
