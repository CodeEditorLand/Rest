//! # Rewrite::Shapes::Payload::Tests::Interactivity_Leaves_Menu_Check_Visibility_To_VSCode: the `WorkbenchInteractivity` stylesheet must not force `visibility` or `opacity` on workbench internals, since that leaks menu check-column ticks

/// The `WorkbenchInteractivity` stylesheet asset must not force `visibility` or
/// `opacity` on workbench internals: VS Code's menu CSS hides
/// `.menu-item-check` until an item is checked, and an `!important` visibility
/// override on `.codicon` leaks the check-column tick onto every menu row.
#[test]
fn Interactivity_Leaves_Menu_Check_Visibility_To_VSCode() {
	let Stylesheet =
		crate::Rewrite::Shapes::Payload::Phase::Workbench_Interactivity::Const;

	assert!(
		!Stylesheet.contains("visibility: visible !important"),
		"WorkbenchInteractivity must not force visibility: visible !important (it reveals the hidden menu check-column codicon on every menu item)"
	);

	assert!(
		!Stylesheet.contains("opacity: 1 !important"),
		"WorkbenchInteractivity must not force opacity: 1 !important (hidden workbench states belong to VS Code)"
	);

	assert!(
		Stylesheet.contains("pointer-events: auto !important"),
		"WorkbenchInteractivity keeps forcing pointer-events: auto on the workbench surfaces"
	);

	assert!(
		Stylesheet.contains(
			Store::Foundation::Vocabulary::Marker::Payload_Interactivity::Const
		),
		"the interactivity stylesheet carries its build-time marker"
	);

	let Program = crate::Rewrite::Shapes::Payload::Entry::Interactivity::Const;

	assert!(
		Program.contains(
			"vs/workbench/browser/media/land-workbench-interactivity.css"
		) && Program.contains("\"link\"")
			&& Program.contains("\"stylesheet\""),
		"the interactivity payload links the real CSS asset"
	);

	assert!(
		!Program.contains("pointer-events: auto !important")
			&& !Program.contains("textContent"),
		"the interactivity payload must not assemble or inject CSS strings at runtime"
	);
}
