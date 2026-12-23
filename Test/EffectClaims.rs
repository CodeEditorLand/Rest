//! # Test::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - `Fact::EffectClaims::Fn(<domains dir>, <Channel.rs>)` reflects every
//!   domain's `Matches` predicate into rows and resolves exact claims against
//!   the channel wire table.
//! - `MUST` carry `Clipboard.Read` and `Clipboard.Write` as exact claims of
//!   `Clipboard`, `grove:` as a prefix of `Grove`, and the shim as a gate.
//! - `MUST` cover all 29 domain modules in dispatch order names.
//! - `MUST` resolve a dotted alias against a channel wire after normalising
//!   dots/colons and case (`Configuration.Inspect` matches
//!   `configuration:inspect`).
//! - `MUST` recover a claim from `CreateEffect` match arms when `Matches`
//!   carries no literal (the generated-`Claims` domain shape).
//! - `MUST` keep a delegated domain's claims (including `Grove`'s `Prefix`)
//!   from the generated `Rows` table, and pin the switched exact domains.
//! - `MUST` reflect the generated 659 claim rows, with 645 `Exact` rows and
//!   388 `MainThread` rows.
//!
//! ## Limits
//!
//! - Reads the pinned Mountain domain directory and `Common::IPC::Channel`
//!   only; does not execute the generated table.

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

use std::path::PathBuf;

use LibraryRest::Fact::EffectClaims;

/// Reflect the real domain modules and assert the claim table shape.
#[test]
fn DomainClaimsAreReflected() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Domains = Root.join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Channel = Root.join("../Common/Configuration/Source/IPC/Channel.rs");

	let Rows = EffectClaims::Fn(&Domains, &Channel)
		.expect("the effect claim table is reflected");

	assert_eq!(Rows.len(), 659, "effect claim rows");

	assert_eq!(
		Rows.iter().filter(|Each| Each.Kind == "Exact").count(),
		645,
		"exact effect claims"
	);

	assert_eq!(
		Rows.iter().filter(|Each| Each.Domain == "MainThread").count(),
		388,
		"MainThread effect claims"
	);

	let Clipboard:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Clipboard" && Each.Kind == "Exact")
		.map(|Each| Each.Method.as_str())
		.collect();

	assert_eq!(
		Clipboard,
		vec!["Clipboard.Read", "Clipboard.Write", "readText", "writeText"],
		"Clipboard claims its exact methods including the MainThread aliases"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Grove"
				&& Each.Method == "grove:"
				&& Each.Kind == "Prefix"
		}),
		"Grove claims its prefix: {Rows:?}"
	);

	assert!(
		Rows.iter().any(|Each| Each.Domain == "Shim" && Each.Kind == "Gate"),
		"the shim is a gate row: {Rows:?}"
	);

	let Domains:Vec<&str> = Rows
		.iter()
		.map(|Each| Each.Domain.as_str())
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect();

	assert_eq!(
		Domains.len(),
		29,
		"all 29 domain modules are reflected: {Domains:?}"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Configuration"
				&& Each.Method == "Configuration.Inspect"
				&& Each.Known
		}),
		"a dotted alias resolves against configuration:inspect: {Rows:?}"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Storage"
				&& Each.Method == "Storage.Get"
				&& Each.Known
		}),
		"Storage.Get resolves against storage:get: {Rows:?}"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Commands"
				&& Each.Method == "Command.Execute"
				&& Each.Known
		}),
		"Command.Execute resolves through the command -> commands alias: {Rows:?}"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "FileSystem"
				&& Each.Method == "FileSystem.ReadFile"
				&& Each.Known
		}),
		"FileSystem.ReadFile resolves through the filesystem -> file alias: {Rows:?}"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Clipboard"
				&& Each.Method == "Clipboard.Read"
				&& !Each.Known
		}),
		"Clipboard.Read has no channel wire and stays unknown: {Rows:?}"
	);

	let Generated =
		Root.join("../Mountain/Configuration/Source/Generated/EffectClaims.rs");

	let GeneratedText = std::fs::read_to_string(&Generated)
		.expect("the generated effect claims module is present");

	assert!(
		GeneratedText.contains(
			"\"Clipboard\" => &[\"Clipboard.Read\", \"Clipboard.Write\", \"readText\", \"writeText\"],"
		),

		"the generated Claims table lists Clipboard's methods"
	);

	assert!(
		GeneratedText
			.contains("pub fn Matches(Domain:&str, MethodName:&str) -> bool {")
			&& GeneratedText
				.contains("\"Grove\" => &[(\"grove:\", \"Prefix\")],"),
		"the generated module exposes the kind-aware Grove matcher"
	);

	let Configuration:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Configuration" && Each.Kind == "Exact")
		.map(|Each| Each.Method.as_str())
		.collect();

	assert_eq!(
		Configuration,
		vec![
			"config.get",
			"config.update",
			"Configuration.Inspect",
			"Configuration.Update",
			"updateConfigurationOption",
			"removeConfigurationOption",
			"$updateConfigurationOption",
			"$removeConfigurationOption"
		],
		"the switched Configuration domain keeps its generated exact claims and MainThread options"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Workspace" && Each.Method == "Workspace.SaveAll"
		}),
		"the switched Workspace domain keeps its generated exact claims: {Rows:?}"
	);

	let SCM:Vec<(&str, &str)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "SCM")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str()))
		.collect();

	assert_eq!(
		SCM,
		vec![
			("vscode.diff", "Exact"),
			("$scm:openDiff", "Exact"),
			("$scm:", "Prefix")
		],
		"the switched SCM domain keeps its generated exact and prefix claims"
	);

	let Webview:Vec<(&str, &str)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Webview")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str()))
		.collect();

	assert_eq!(
		Webview,
		vec![
			("$resolveCustomEditor", "Exact"),
			("$webview:", "Prefix"),
			("webview.", "Prefix"),
			("resolveCustomEditor", "Exact"),
			("$createWebviewPanel", "Exact"),
			("createWebviewPanel", "Exact"),
			("$disposeWebview", "Exact"),
			("disposeWebview", "Exact"),
			("$reveal", "Exact"),
			("reveal", "Exact"),
			("$setTitle", "Exact"),
			("setTitle", "Exact"),
			("$setIconPath", "Exact"),
			("setIconPath", "Exact"),
			("$setHtml", "Exact"),
			("setHtml", "Exact"),
			("$setOptions", "Exact"),
			("setOptions", "Exact"),
			("$postMessage", "Exact"),
			("postMessage", "Exact"),
			("$registerWebviewViewProvider", "Exact"),
			("registerWebviewViewProvider", "Exact"),
			("$unregisterWebviewViewProvider", "Exact"),
			("unregisterWebviewViewProvider", "Exact"),
			("$setWebviewViewTitle", "Exact"),
			("setWebviewViewTitle", "Exact"),
			("$setWebviewViewDescription", "Exact"),
			("setWebviewViewDescription", "Exact"),
			("$setWebviewViewBadge", "Exact"),
			("setWebviewViewBadge", "Exact"),
			("$show", "Exact"),
			("show", "Exact"),
			("$registerCustomEditorProvider", "Exact"),
			("registerCustomEditorProvider", "Exact"),
			("$unregisterEditorProvider", "Exact"),
			("unregisterEditorProvider", "Exact"),
			("$registerSerializer", "Exact"),
			("registerSerializer", "Exact"),
			("$unregisterSerializer", "Exact"),
			("unregisterSerializer", "Exact")
		],
		"the switched Webview domain keeps its generated exact and prefix claims"
	);

	let Terminal:Vec<(&str, &str)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Terminal")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str()))
		.collect();

	assert_eq!(
		Terminal,
		vec![
			("$terminal:", "Prefix"),
			("Terminal.", "Prefix"),
			("registerCompletionProvider", "Exact"),
			("registerProcessSupport", "Exact"),
			("registerProfileProvider", "Exact"),
			("registerQuickFixProvider", "Exact"),
			("sendProcessData", "Exact"),
			("sendProcessExit", "Exact"),
			("sendProcessProperty", "Exact"),
			("sendProcessReady", "Exact"),
			("startLinkProvider", "Exact"),
			("startSendingCommandEvents", "Exact"),
			("startSendingDataEvents", "Exact"),
			("stopLinkProvider", "Exact"),
			("stopSendingCommandEvents", "Exact"),
			("stopSendingDataEvents", "Exact"),
			("unregisterCompletionProvider", "Exact"),
			("unregisterProfileProvider", "Exact"),
			("unregisterQuickFixProvider", "Exact")
		],
		"the switched Terminal domain keeps its generated prefix claims and MainThread exact claims"
	);
}

/// A domain whose `Matches` reads generated `Claims` (no literal) still has
/// its `CreateEffect` arms reflected, and dotted aliases resolve.
#[test]
fn ArmsRecoverClaimsAndAliasesResolve() {
	let Base = std::env::temp_dir()
		.join(format!("effect-claims-{}", std::process::id()));

	let Domains = Base.join("Domains");

	std::fs::create_dir_all(&Domains).expect("fixture dir");

	std::fs::write(
		Domains.join("Probe.rs"),
		r#"pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Probe").contains(&MethodName)
}

pub fn CreateEffect(MethodName:&str) -> Option<u32> {
	match MethodName {
		"Probe.Read" | "Probe.Write" => Some(1),
		_ => None,
	}
}
"#,
	)
	.expect("fixture domain");

	let Channel = Base.join("Channel.rs");

	std::fs::write(
		&Channel,
		"DefineChannels! {\n	ProbeRead => \"probe:read\",\n}\n",
	)
	.expect("fixture channel");

	let Rows = EffectClaims::Fn(&Domains, &Channel).expect("fixture reflects");

	let Probe:Vec<(&str, bool)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Probe")
		.map(|Each| (Each.Method.as_str(), Each.Known))
		.collect();

	assert_eq!(
		Probe,
		vec![("Probe.Read", true), ("Probe.Write", false)],
		"arms build the claims and normalise the alias: {Rows:?}"
	);

	let _ = std::fs::remove_dir_all(&Base);
}
