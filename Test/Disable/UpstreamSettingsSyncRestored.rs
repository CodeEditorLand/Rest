//! # Test::Disable::UpstreamSettingsSyncRestored: the upstream settings-sync contribution and authentication bridge stay compiled; Mountain answers the `userDataSync*` channels and authentication reverse routes itself

/// The upstream settings-sync contribution and the authentication bridge stay
/// compiled instead of being blanked to the inert body: Mountain answers the
/// `userDataSync*` channels and the authentication reverse routes itself, and
/// the `github-authentication` provider registers through the extension host.
#[test]
pub fn Fn() {
	let Witness = LibraryRest::Disable::Witness::Fn();

	let Active: Vec<LibraryRest::Disable::Selection::DisableSelectionRow> =
		Witness
			.iter()
			.filter(|Each| !LibraryRest::Disable::Retained::Fn(Each))
			.cloned()
			.collect();

	for Module in [
		"workbench/contrib/userDataSync/browser/userDataSync.contribution.js",
		"workbench/api/common/extHostAuthentication.js",
		"workbench/api/browser/mainThreadAuthentication.js",
	] {
		assert!(
			!Witness.iter().any(|Each| Each.Module == Module),
			"{Module} must not be a disable witness: Mountain answers the \
			 sync channels and the authentication routes"
		);

		let Target = format!("Target/Static/Application/vs/{Module}");

		assert_eq!(
			LibraryRest::Disable::Fn::Fn(
				&Active,
				&Target,
				"export function register() {}\n"
			),
			LibraryRest::Disable::Outcome::DisableOutcomeEnum::NotOwned,
			"{Module} must not be blanked in the Tauri product"
		);
	}
}
