//! # Test::LifecyclePhase: VS Code's lifecycle phases reflected with origins
//!
//! ## Contract
//!
//! - `Fact::LifecyclePhase::Fn(<lifecycle.ts>)` reflects every member of VS
//!   Code's `LifecyclePhase` enum into `Common::LifecyclePhase::Row` with
//!   `Name`, `Value` and `Origin`
//!   (`vs/workbench/services/lifecycle/common/lifecycle.ts:<line>`).
//! - `MUST` keep the upstream values and declaration order: `Starting = 1`,
//!   `Ready = 2`, `Restored = 3`, `Eventually = 4`.
//! - `MUST` carry an origin on every row.
//!
//! ## Limits
//!
//! - Reads the pinned upstream file only; asserts the four enum members.
//!
//! Because: Mountain's lifecycle phases mirror VS Code's `LifecyclePhase`;
//! this test pins the reflection against the real file.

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

use std::path::PathBuf;

use LibraryRest::Fact::LifecyclePhase;

/// Reflect VS Code's `LifecyclePhase` and assert its members and values.
#[test]
fn UpstreamLifecyclePhaseIsReflected() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src/vs")
		.join("workbench/services/lifecycle/common/lifecycle.ts");

	let Rows = LifecyclePhase::Fn(&Path)
		.expect("the VS Code lifecycle phase enum is reflected");

	let Expected =
		[("Starting", 1u32), ("Ready", 2), ("Restored", 3), ("Eventually", 4)];

	assert_eq!(
		Rows.len(),
		Expected.len(),
		"the whole enum is reflected: {Rows:?}"
	);

	for (Row, (Name, Value)) in Rows.iter().zip(Expected) {
		assert_eq!(Row.Name, Name, "declaration order matches upstream");

		assert_eq!(Row.Value, Value, "{Name} keeps its upstream value");

		assert!(
			Row.Origin.starts_with(
				"vs/workbench/services/lifecycle/common/lifecycle.ts:"
			),
			"{Name} carries its upstream origin: {}",
			Row.Origin
		);
	}
}
