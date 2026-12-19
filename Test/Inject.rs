//! # Test::Inject: the payload is explicit and the marker is the evidence
//!
//! ## Contract
//!
//! - Suite over `Inject::Fn(<Text>, <Marker>, <Payload>) -> Outcome`: the exact
//!   prepended text `\n/* <Marker> */\n(<Payload>)();\n`, a second injection
//!   answers `AlreadyPresent`, and a whitespace payload answers `Refused`.
//! - `MUST` expose twelve unique `__LAND_`-prefixed workbench markers, each
//!   idempotent (mechanism: `Inject::Markers`).
//! - `MUST` select only the workbench module path: `IsWorkbench` accepts both
//!   separator spellings of `vs/code/electron-browser/workbench/workbench.js`
//!   and rejects `vs/workbench/workbench.desktop.main.js` (mechanism:
//!   `ends_with` on the normalised path).
//!
//! ## Limits
//!
//! - Uses one synthetic payload and one synthetic module; the real workbench
//!   module is not compiled.
//! - Does not test a marker containing `*/`, nor a payload whose free variables
//!   do not resolve.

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

/// The whole prepended text matches the marked program shape.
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

/// A second injection of the same marker reports `AlreadyPresent`.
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

/// A whitespace-only payload is refused.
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

/// Every workbench marker is unique, `__LAND_`-prefixed and idempotent.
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

/// `IsWorkbench` accepts both separator spellings of the workbench module
/// and rejects the desktop main barrel.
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
