//! The `Facts` macros expanded in a real crate against the real store.

// Services: expanded from the redb Service table.
Facts::Services! { "../../Target/Knowledge.redb" }

// Notice: expanded from the Claim rows for Rest (Rest claims nothing, so Needs
// is empty).
Facts::Notice! { "../../Target/Knowledge.redb", "Rest" }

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

#[test]
fn notice_macro_expands_from_claims() {
	assert_eq!(Notice::Element, "Rest");

	assert!(Notice::Needs.is_empty(), "Rest claims no artefacts");
}
