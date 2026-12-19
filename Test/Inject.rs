//! # Test::Inject: the payload is explicit and the marker is the evidence
//!
//! ## What this is
//!
//! `Inject::Fn` over the workbench startup module: the exact prepended shape,
//! the second run, an empty payload, and the module selector.
//!
//! ## Why it exists
//!
//! Output built this text with `Function.prototype.toString()`, which drops the
//! closure - an injected program that read a module binding was emitted
//! incomplete and nothing reported it. The payload here is a string the caller
//! supplies, so the defect becomes a capture obligation instead of a silent
//! truncation.
//!
//! ## What it refuses
//!
//! - A shape-only assertion: the whole prepended text is compared.
//! - A second injection: it must be `AlreadyPresent`, not a duplicate program.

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

use Rest::Inject;

/// A payload with no free variables.
const Payload:&str = "() => { document.body.style.paddingTop = '28px'; }";

#[test]
fn ProgramIsPrependedUnderItsMarker() {
	let Outcome = Inject::Fn(
		"const workbench = 1;\n",
		Inject::MacTitlebarOffsetMarker,
		Payload,
	);

	let Text = match Outcome {
		Inject::Outcome::Prepended(Each) => Each,

		Other => {
			panic!("expected a prepend, got {:?}", Other);
		},
	};

	assert_eq!(
		Text,
		format!(
			"\n/* {} */\n({})();\nconst workbench = 1;\n",
			Inject::MacTitlebarOffsetMarker,
			Payload
		)
	);
}

#[test]
fn SecondInjectionIsAlreadyPresent() {
	let First = match Inject::Fn(
		"const workbench = 1;\n",
		Inject::MacTitlebarOffsetMarker,
		Payload,
	) {
		Inject::Outcome::Prepended(Each) => Each,

		Other => {
			panic!("expected a prepend, got {:?}", Other);
		},
	};

	assert_eq!(
		Inject::Fn(&First, Inject::MacTitlebarOffsetMarker, Payload),
		Inject::Outcome::AlreadyPresent
	);
}

#[test]
fn EmptyPayloadIsRefused() {
	assert_eq!(
		Inject::Fn(
			"const workbench = 1;\n",
			Inject::MacTitlebarOffsetMarker,
			"  \n"
		),
		Inject::Outcome::Refused
	);
}

#[test]
fn EveryWorkbenchMarkerIsUniqueAndIdempotent() {
	let Markers = Inject::Markers();

	assert_eq!(Markers.len(), 12);

	let Unique:std::collections::BTreeSet<&&str> = Markers.iter().collect();

	assert_eq!(Unique.len(), Markers.len());

	for Each in &Markers {
		assert!(Each.starts_with("__LAND_"), "{}", Each);

		let First = match Inject::Fn("const a = 1;\n", Each, "() => {}") {
			Inject::Outcome::Prepended(Text) => Text,

			Other => {
				panic!("{} must prepend: {:?}", Each, Other);
			},
		};

		assert_eq!(
			Inject::Fn(&First, Each, "() => {}"),
			Inject::Outcome::AlreadyPresent,
			"{}",
			Each
		);
	}
}

#[test]
fn WorkbenchModuleIsSelected() {
	assert!(Inject::IsWorkbench(
		"Target/Static/Application/vs/code/electron-browser/workbench/\
		 workbench.js"
	));

	assert!(Inject::IsWorkbench(
		"vs\\code\\electron-browser\\workbench\\workbench.js"
	));

	assert!(!Inject::IsWorkbench("vs/workbench/workbench.desktop.main.js"));
}
