//! # Server::Polyfill::Tests: shell polyfill source contracts
//!
//! ## Contract
//!
//! - `InstallEventCarriesLocalAndProfileLocation`: the `extensions`
//!   `onDidInstallExtensions` mapping in `Rewrite/Polyfill/IPCRenderer.ts`
//!   forwards the full `local` `ILocalExtension` envelope Mountain emits and
//!   always supplies a `profileLocation` (the event's own when present, else
//!   the default profile `vscode-userdata:/User/extensions.json`). VS Code's
//!   `ProfileAwareExtensionManagementChannelClient.filterEvent` drops events
//!   with an undefined/mismatched `profileLocation`, and
//!   `ExtensionsWorkbenchService.onDidInstallExtensions` adds the extension to
//!   its installed list only from `event.local`; regressing either leaves the
//!   Extensions view empty after a successful VSIX install.
//! - `UninstallEventCarriesProfileLocation`: the uninstall event mapping uses
//!   the same `profileLocation` rule so uninstall notifications reach the
//!   workbench for the current profile.
//! - `NoExtensionEventSendsUndefinedProfileLocation`: no extension event
//!   mapping hard-codes `profileLocation: undefined`.
//! - `RunActionReplyIsOwnedByCommandBridge`: `registerRunActionListener` leaves
//!   every round-trip payload carrying a `RequestIdentifier` to Sky's
//!   `InstallCommands` bridge (which executes the command once and answers
//!   Mountain with the real serialized result) and never resolves the pending
//!   request with a hard-coded `Result: null`.

/// The bundled shell polyfill source.
const IPCRenderer:&str = include_str!("../../Rewrite/Polyfill/IPCRenderer.ts");

#[test]
fn InstallEventCarriesLocalAndProfileLocation() {

	assert!(IPCRenderer.contains("function MapInstallExtensionsEvent"));

	assert!(IPCRenderer.contains("Result.local = Obj.local"));

	assert!(IPCRenderer.contains("profileLocation: ProfileLocationOf(Obj)"));

	assert!(IPCRenderer.contains("function ProfileLocationOf"));

	assert!(IPCRenderer.contains("DefaultProfileExtensionsResource"));

	assert!(IPCRenderer.contains("\"/User/extensions.json\""));
}

#[test]
fn UninstallEventCarriesProfileLocation() {

	let Start = IPCRenderer
		.find("function MapUninstallExtensionEvent")
		.expect("MapUninstallExtensionEvent is declared");

	let End = IPCRenderer[Start..]
		.find("\n}\n")
		.map(|Offset| Start + Offset)
		.expect("MapUninstallExtensionEvent is closed");

	assert!(
		IPCRenderer[Start..End]
			.contains("profileLocation: ProfileLocationOf(Obj)")
	);
}

#[test]
fn NoExtensionEventSendsUndefinedProfileLocation() {

	assert!(!IPCRenderer.contains("profileLocation: undefined"));
}

#[test]
fn RunActionReplyIsOwnedByCommandBridge() {

	let Start = IPCRenderer
		.find("private registerRunActionListener(")
		.expect("registerRunActionListener is declared");

	let End = IPCRenderer[Start..]
		.find("\n\t/**\n\t * Cleanup method")
		.map(|Offset| Start + Offset)
		.expect("registerRunActionListener is closed");

	let Listener = &IPCRenderer[Start..End];

	assert!(Listener.contains("if (RequestIdentifier) return;"));

	assert!(!Listener.contains("Result: null"));

	assert!(!Listener.contains("ResolveUIRequest"));

	assert!(Listener.contains("Listener as ("));
}
