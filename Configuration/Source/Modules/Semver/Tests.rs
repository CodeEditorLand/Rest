//! # Modules::Semver::Tests: semver range tests: engine ranges, prerelease ordering, unknown ranges and placement helpers

use super::{Accepts, Exact_Pin, Normalize_Range, Satisfies, Version_Order};

#[test]
fn common_engine_ranges_are_checked() {
	for (Range, Version, Expected) in [
		(">=18", "20.11.1", true),
		(">=18", "16.20.0", false),
		("^18.0.0", "18.20.4", true),
		("^18.0.0", "19.0.0", false),
		("^18.0.0", "17.9.1", false),
		("~20.11.0", "20.11.5", true),
		("~20.11.0", "20.12.0", false),
		("18.x", "18.2.0", true),
		("18.x", "19.0.0", false),
		(">=16 <19", "18.0.0", true),
		(">=16 <19", "20.0.0", false),
		("^0.2.3", "0.2.9", true),
		("^0.2.3", "0.3.0", false),
		("^0.0.3", "0.0.3", true),
		("^0.0.3", "0.0.4", false),
		("20 || 22", "22.0.0", true),
		("20 || 22", "21.0.0", false),
		("*", "1.2.3", true),
		("x", "0.0.1", true),
		("18.0.0 - 20.0.0", "19.0.0", true),
		("18.0.0 - 20.0.0", "21.0.0", false),
		("<=18.2", "18.2.9", true),
		("<=18.2", "18.3.0", false),
		("=18.2.3", "18.2.3", true),
		("=18.2.3", "18.2.4", false),
		(">18.2", "18.3.0", true),
		(">18.2", "18.2.9", false),
		(">= 18.0.0", "18.0.1", true),
		("^18.0.0", "v18.19.0", true),
	] {
		assert_eq!(
			Satisfies(Range, Version),
			Some(Expected),
			"{Range} against {Version}"
		);
	}
}

#[test]
fn prerelease_suffix_is_ignored_for_ordering() {
	assert_eq!(Satisfies(">=18", "20.11.1-nightly"), Some(true));

	assert_eq!(Satisfies("^18.0.0", "18.20.4+build.7"), Some(true));
}

#[test]
fn unknown_ranges_are_conservative() {
	for Range in ["latest", "npm:node@18", "!=18.0.0", ">=abc", "1.2.3.4"] {
		assert_eq!(
			Satisfies(Range, "20.0.0"),
			None,
			"range {Range} must be unknown"
		);
	}

	assert_eq!(Satisfies(">=18", "not-a-version"), None);
}

#[test]
fn placement_range_helpers_share_the_same_matcher() {
	assert_eq!(Normalize_Range("  "), "*");

	assert_eq!(Normalize_Range(" ^1.2.3 "), "^1.2.3");

	assert!(Accepts("^1.0.0", Some("1.4.0")));

	assert!(!Accepts("^1.0.0", Some("2.0.0")));

	assert!(Accepts("^1.0.0", None));

	assert!(Exact_Pin("=0.0.2-205", "0.0.2-205"));

	assert!(Exact_Pin("v0.0.2-205", "0.0.2-205"));

	assert!(!Exact_Pin("^0.0.2-205", "0.0.2-205"));

	assert_eq!(
		Version_Order("0.0.2-205", "0.0.2-206"),
		std::cmp::Ordering::Less
	);

	assert_eq!(
		Version_Order("1.0.0", "1.0.0-rc.1"),
		std::cmp::Ordering::Greater
	);
}
