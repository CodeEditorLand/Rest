//! # Test::Replace: a literal rewrite reports its own absence
//!
//! ## Contract
//!
//! - Suite over `Replace::Fn(<Text>, <Rules>, <Marker>)`: the four `network.js`
//!   resource paths are shortened by one segment, the marker is prepended, a
//!   second run is `Unchanged`, and a partially absent rule set reports the
//!   absent literal.
//! - `MUST` report every absent literal in `Absent(<Find>)` or
//!   `Changed.Absent`, never as applied (mechanism: `Outcome`).
//! - `MUST` derive the four rules from `Replace::PackageRoot` through
//!   `Replace::Rules`, so another layout produces another rule set (mechanism:
//!   `Replace::Rules`).
//!
//! ## Limits
//!
//! - Uses synthetic text shaped like `network.js`; the real module is not
//!   rewritten.
//! - Does not test a rule that matches more than once, because `Replace::Fn`
//!   replaces only the first occurrence.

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

use Rest::Replace;

/// One rule.
fn Rule(Find:&str, With:&str) -> Replace::Rule {
	Replace::Rule { Find:Find.to_string(), With:With.to_string() }
}

/// The four paths, in the form `network.js` emits.
const Source:&str = concat!(
	"const builtinExtensionsPath = 'vs/../../extensions';\n",
	"const nodeModulesPath = 'vs/../../node_modules';\n",
	"const nodeModulesAsarPath = 'vs/../../node_modules.asar';\n",
	"const nodeModulesAsarUnpackedPath = \
	 'vs/../../node_modules.asar.unpacked';\n",
);

/// Every rule applies, the marker is prepended and no `vs/../../` path remains.
#[test]
fn TheFourPathsAreOneSegmentShorter() {
	let Outcome = Replace::Fn(
		Source,
		&Replace::NodeModules(),
		Some(Replace::NodeModulesMarker),
	);

	let Text = match Outcome {
		Replace::Outcome::Changed { Text, Absent } => {
			assert!(Absent.is_empty(), "every rule applied");

			Text
		},

		Other => {
			panic!("expected a change, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Replace::NodeModulesMarker));

	assert!(Text.contains("'vs/../extensions'"));

	assert!(Text.contains("'vs/../node_modules'"));

	assert!(Text.contains("'vs/../node_modules.asar'"));

	assert!(Text.contains("'vs/../node_modules.asar.unpacked'"));

	assert!(!Text.contains("'vs/../../"));
}

/// A second run over the marker-carrying text is `Unchanged`.
#[test]
fn SecondRunIsUnchanged() {
	let First = match Replace::Fn(
		Source,
		&Replace::NodeModules(),
		Some(Replace::NodeModulesMarker),
	) {
		Replace::Outcome::Changed { Text, .. } => Text,

		Other => {
			panic!("expected a change, got {:?}", Other);
		},
	};

	let Second = Replace::Fn(
		&First,
		&Replace::NodeModules(),
		Some(Replace::NodeModulesMarker),
	);

	assert_eq!(Second, Replace::Outcome::Unchanged);
}

/// One applied rule and one absent rule produce `Changed` with the absent
/// literal listed.
#[test]
fn PartiallyAbsentRuleIsReported() {
	let Text = "const other = 'vs/../../extensions';\n";

	let Outcome = Replace::Fn(
		Text,
		&[
			Rule("'vs/../../extensions'", "'vs/../extensions'"),
			Rule("'vs/../../node_modules'", "'vs/../node_modules'"),
		],
		None,
	);

	match Outcome {
		Replace::Outcome::Changed { Text, Absent } => {
			assert!(Text.contains("'vs/../extensions'"));

			assert_eq!(Absent, vec!["'vs/../../node_modules'".to_string()]);
		},

		Other => {
			panic!(
				"one rule applies, so the pass changes the text: {:?}",
				Other
			);
		},
	}
}

/// With every literal absent the outcome is `Absent` with all four finds.
#[test]
fn EveryLiteralAbsentIsAbsent() {
	let Outcome = Replace::Fn(
		"const unrelated = 1;\n",
		&Replace::NodeModules(),
		Some(Replace::NodeModulesMarker),
	);

	assert_eq!(
		Outcome,
		Replace::Outcome::Absent(
			Replace::NodeModules().into_iter().map(|Each| Each.Find).collect()
		)
	);
}

/// A rule that does not match its literal leaves the other paths intact.
#[test]
fn UnrelatedTextIsPreserved() {
	let Outcome = Replace::Fn(
		Source,
		&[Rule("'vs/../../extensions'", "'vs/../extensions'")],
		None,
	);

	match Outcome {
		Replace::Outcome::Changed { Text, .. } => {
			assert!(
				Text.contains(
					"const nodeModulesPath = 'vs/../../node_modules';"
				)
			);
		},

		Other => {
			panic!("expected a change, got {:?}", Other);
		},
	}
}

/// The four rules are one layout difference, not four facts.
#[test]
fn RulesAreDerivedFromTheLayouts() {
	let Root = Replace::PackageRoot { Original:"vs/../../", Selected:"vs/../" };

	let Rules = Replace::Rules(&Root);

	assert_eq!(Rules.len(), Replace::Packages.len());

	for Each in &Rules {
		assert!(Each.Find.contains(&Root.Original), "{:?}", Each);

		assert!(Each.With.contains(&Root.Selected), "{:?}", Each);
	}

	assert_eq!(Replace::Rules(&Replace::Witness()), Replace::NodeModules());
}

/// A different deployment layout produces different rules, without code edits.
#[test]
fn AnotherLayoutProducesAnotherRuleSet() {
	let Rules = Replace::Rules(&Replace::PackageRoot {
		Original:"vs/../../",
		Selected:"vs/../../../",
	});

	assert!(
		Rules.iter().all(|Each| Each.With.starts_with("'vs/../../../")),
		"{:?}",
		Rules
	);
}
