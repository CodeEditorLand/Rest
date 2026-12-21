//! # Test::Fact: `Fact` macro expanded against the real store
//!
//! ## Contract
//!
//! - `Fact::Services! { "../../Target/Knowledge.redb" }`: expands the
//!   `Services` table and `Known` membership from the redb Service table.
//! - Suite asserts `Services.len() > 700`, `Known("fileService")` and
//!   `Known("telemetryService")` are true, and `Known("notARealService")` is
//!   false.
//! - Refuses an undeclared service id as `Known == false` (mechanism:
//!   `assert!`).
//! - `scan_file_walk_excludes_test_fixtures`: `Rest::Fact::Scan::File::Fn`
//!   selects product `.ts`/`.tsx` and skips `test`/`tests`/`__tests__` segments
//!   and `*.test.ts` names (mechanism: `Is_Test`).
//!
//! ## Limits
//!
//! - Depends on the generated `Target/Knowledge.redb` store.
//! - Asserts membership only, not the service metadata or table order.
//! - The walk test uses a scratch tree of empty modules; it does not parse them.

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

// Services: expanded from the redb Service table.
Fact::Services! { "../../Target/Knowledge.redb" }

/// The macro expands the derived table with the expected membership.
#[test]
fn services_macro_expands_the_derived_table() {
	assert!(
		Services.len() > 700,
		"expected the derived table, got {}",
		Services.len()
	);

	assert!(Known("fileService"), "fileService is a declared VSCode service");

	assert!(
		Known("telemetryService"),
		"telemetryService is a declared VSCode service"
	);

	assert!(!Known("notARealService"), "an undeclared id is not known");
}

/// The candidate-file walk skips test fixtures and keeps product source.
#[test]
fn scan_file_walk_excludes_test_fixtures() {
	let Scratch = std::env::temp_dir()
		.join(format!("rest-fact-scan-file-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	let Files = [
		("vs/platform/instantiation/common/instantiation.ts", "product"),
		(
			"vs/platform/instantiation/test/common/instantiationService.test.ts",
			"test-dir",
		),
		("vs/workbench/api/common/extHost.test.ts", "test-name"),
		("vs/base/common/tests/helper.ts", "tests-dir"),
		("vs/base/common/__tests__/helper.ts", "dunder-tests"),
	];

	for (Relative, _) in Files {
		let At = Scratch.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, "export {};\n").expect("write");
	}

	let Found = Rest::Fact::Scan::File::Fn(&Scratch);

	let Names:Vec<&str> =
		Found.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names
			.contains(&"vs/platform/instantiation/common/instantiation.ts"),
		"product source is selected: {Names:?}"
	);

	for (Relative, Kind) in Files {
		if Kind == "product" {
			continue;
		}

		assert!(
			!Names.contains(&Relative),
			"{Kind} path must be skipped: {Relative}"
		);
	}

	let _ = std::fs::remove_dir_all(&Scratch);
}
