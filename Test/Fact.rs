//! # Test::Fact: `Fact` macro expanded against the real store
//!
//! ## Contract
//!
//! - `Fact::Services! { "../../Target/Knowledge.redb" }`: expands the `Services`
//!   table and `Known` membership from the redb Service table.
//! - Suite asserts `Services.len() > 700`, `Known("fileService")` and
//!   `Known("telemetryService")` are true, and `Known("notARealService")` is
//!   false.
//! - Refuses an undeclared service id as `Known == false` (mechanism:
//!   `assert!`).
//!
//! ## Limits
//!
//! - Depends on the generated `Target/Knowledge.redb` store.
//! - Asserts membership only, not the service metadata or table order.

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
