//! # Test::Replace: a literal rewrite reports its own absence
//!
//! ## What this is
//!
//! `Replace::Fn` over the four `network.js` resource paths: the rewrite, the
//! marker, the second run, and a rule whose literal is gone.
//!
//! ## Why it exists
//!
//! `String.replace` returns the original text when the literal is missing, so a
//! transform built on it reports success while changing nothing - the failure
//! class this module replaces. `AbsentRuleIsReported` is that case made loud.
//!
//! ## What it refuses
//!
//! - An assertion on the marker alone: the rewritten paths are read back.
//! - A second run that is merely "not an error": it must be `Unchanged`.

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
