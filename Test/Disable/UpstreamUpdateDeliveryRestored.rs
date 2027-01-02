//! # Test::Disable::UpstreamUpdateDeliveryRestored: the upstream update contribution is not a disable witness: Mountain delivers updates through the `CELUpdateService` substitute, so the upstream original stays compiled

/// The upstream update contribution is not a disable witness: Mountain
/// delivers updates through the `CELUpdateService` substitute, so the upstream
/// original stays compiled instead of being blanked to the inert body. The
/// retained issue contributions stay compiled, and the Electron-only process
/// explorer stays disabled until a native provider exists.
#[test]
pub fn Fn() {
	let Witness = LibraryRest::Disable::Witness::Fn();

	let Active: Vec<LibraryRest::Disable::Selection::DisableSelectionRow> =
		Witness
			.iter()
			.filter(|Each| !LibraryRest::Disable::Retained::Fn(Each))
			.cloned()
			.collect();

	let Update = "workbench/contrib/update/browser/update.contribution.js";

	assert!(
		!Witness.iter().any(|Each| Each.Module == Update),
		"UpdateDelivery must not be a disable witness: Mountain update handlers \
		 and the CELUpdateService substitute deliver updates"
	);

	let Module = format!("Target/Static/Application/vs/{Update}");

	assert_eq!(
		LibraryRest::Disable::Fn::Fn(
			&Active,
			&Module,
			"export function register() {}\n"
		),
		LibraryRest::Disable::Outcome::DisableOutcomeEnum::NotOwned,
		"the upstream update contribution must not be blanked"
	);

	for Module in [
		"workbench/contrib/issue/browser/issue.contribution.js",
		"workbench/contrib/issue/electron-browser/issue.contribution.js",
	] {
		let Selection = Witness
			.iter()
			.find(|Each| Each.Module == Module)
			.unwrap_or_else(|| panic!("{Module} stays a retained witness"));

		assert!(
			LibraryRest::Disable::Retained::Fn(Selection),
			"{Module} must stay retained so its service registrations are not blanked"
		);
	}

	let ProcessExplorer = Witness
		.iter()
		.find(|Each| {
			Each.Module
				== "workbench/contrib/processExplorer/electron-browser/processExplorer.contribution.js"
		})
		.expect(
			"ProcessExplorer stays a witness until a native process provider exists",
		);

	assert!(
		!LibraryRest::Disable::Retained::Fn(ProcessExplorer),
		"ProcessExplorer is not retained: its Electron native host is absent"
	);

	assert!(
		LibraryRest::Disable::Fn::Fn(
			&Active,
			"Target/Static/Application/vs/workbench/contrib/processExplorer/electron-browser/processExplorer.contribution.js",
			"export function register() {}\n"
		) == LibraryRest::Disable::Outcome::DisableOutcomeEnum::Disabled(
			LibraryRest::Disable::Body::Const.to_string()
		),
		"ProcessExplorer stays disabled in the Tauri product"
	);
}
