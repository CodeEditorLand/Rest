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

/// The bundled shell polyfill source: the entry and its decomposed leaves.
const IPCRenderer: &str = concat!(
	include_str!("../../Rewrite/Polyfill/IPCRenderer.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Class/IPCRendererImpl.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/ResolveChannelEvent.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeChannelEvent.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/SubscribeWire.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/BufferValue.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/BuildIPCMessage.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/DecodeWireBuffer.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/IsVSBuffer.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/ParseIPCMessage.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/SerializeIPC.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Codec/ShapeBinaryResult.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/GetIPCRenderer.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/InstallIPCRendererShim.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Routing/CoerceTauriParameters.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Routing/InvokeMountainRaw.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Routing/MapChannelMethodToTauri.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Routing/ToTauriValue.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/SharedProcess/ServeSharedProcessPort.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Watch/RecordWatchHandle.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Function/Watch/WatchRequestKey.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Generated/DescriptorTables.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Interface/ChannelEventWire.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Interface/IPCRenderer.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Interface/IPCRendererEvent.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Interface/SendToRequest.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Type/ReplyHandler.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/FileSystemWirePrefix.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/InternalVSCodeChannels.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/ServedSharedProcessNonces.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/SharedProcessResponseChannel.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/TextDecoderInstance.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/TextEncoderInstance.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/UtilityProcessWorkerResponseChannel.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/VSCodeEventWires.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/VSCodeSendCommands.ts"),
	"\n",
	include_str!("../../Rewrite/Polyfill/IPCRenderer/Value/WatchHandles.ts"),
);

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

#[test]
fn DescriptorTablesMatchGeneratedRowsAndRejectUnknownChannels() {
	let Generated = IPCRenderer
		.find("Generated by Maintain Codegen Sync from Common::IPC::Descriptor::Table::Renderer")
		.expect("generated DescriptorTables module is included");

	let Generated_Tail = &IPCRenderer[Generated..];

	assert_eq!(Generated_Tail.matches("\"vscode:openDevTools\": \"nativeHost:openDevTools\"").count(), 1);

	assert_eq!(Generated_Tail.matches("\"vscode:reloadWindow\": \"nativeHost:reload\"").count(), 1);

	assert_eq!(Generated_Tail.matches("\"vscode:toggleDevTools\": \"nativeHost:toggleDevTools\"").count(), 1);

	assert_eq!(Generated_Tail.matches("\"vscode:runAction\": \"sky://command/execute\"").count(), 1);

	assert_eq!(Generated_Tail.matches("\"vscode:showInfoMessage\": \"sky://notification/show\"").count(), 1);

	for Internal in [
		"vscode:hello",
		"vscode:message",
		"vscode:createSharedProcessChannelConnection",
		"vscode:createSharedProcessChannelConnectionResult",
	] {
		assert!(Generated_Tail.contains(&format!("\"{Internal}\",")), "{Internal}");
	}

	// Negative controls: internal control channels are not send/event rows, and
	// unlisted channels never appear in the generated tables.
	assert!(!Generated_Tail.contains("\"vscode:hello\": \"nativeHost:"));

	assert!(!Generated_Tail.contains("\"vscode:hello\": \"sky://"));

	assert!(!Generated_Tail.contains("\"vscode:unknownChannel\":"));

	assert!(!Generated_Tail.contains("\"vscode:unknownEvent\":"));

	assert!(IPCRenderer.contains("import { VSCodeSendCommands } from \"../Generated/DescriptorTables.js\";"));

	assert!(IPCRenderer.contains("import { VSCodeEventWireChannels } from \"../Generated/DescriptorTables.js\";"));

	assert!(IPCRenderer.contains("import { InternalVSCodeChannels } from \"../Generated/DescriptorTables.js\";"));

	assert!(IPCRenderer.contains("const Reshapers: Record<GeneratedEventChannel, (Payload: unknown, Argument?: unknown) => unknown> ="));
}
