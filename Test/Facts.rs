//! # Rest::Test::Facts: `Facts` macro expanded against the real store
//!
//! ## What this is
//!
//! Expands `Facts::Services!` (the redb Service table, >700 entries, `Known`
//! membership) in a real crate against `Target/Knowledge.redb`.
//!
//! ## What it refuses
//!
//! - An undeclared service id is `Known == false`: a mismatch fails the
//!   assertions.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

// Services: expanded from the redb Service table.
Facts::Services! { "../../Target/Knowledge.redb" }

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
