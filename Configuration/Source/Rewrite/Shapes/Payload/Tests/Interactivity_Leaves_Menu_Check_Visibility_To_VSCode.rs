//! # Rewrite::Shapes::Payload::Tests::Interactivity_Leaves_Menu_Check_Visibility_To_VSCode

/// The compiled `WorkbenchInteractivity` payload must not force `visibility` or
/// `opacity` on workbench internals: VS Code's menu CSS hides
/// `.menu-item-check` until an item is checked, and an `!important` visibility
/// override on `.codicon` leaks the check-column tick onto every menu row.
#[test]
fn Interactivity_Leaves_Menu_Check_Visibility_To_VSCode() {

	let Program = crate::Rewrite::Shapes::Payload::Entry::Interactivity::Const;

	assert!(
		!Program.contains("visibility: visible !important"),

		"WorkbenchInteractivity must not force visibility: visible !important (it reveals the hidden menu check-column codicon on every menu item)"
	);

	assert!(
		!Program.contains("opacity: 1 !important"),

		"WorkbenchInteractivity must not force opacity: 1 !important (hidden workbench states belong to VS Code)"
	);

	assert!(
		Program.contains("pointer-events: auto !important"),

		"WorkbenchInteractivity keeps forcing pointer-events: auto on the workbench surfaces"
	);
}
