/// Reflect the real domain modules (leaf directories and legacy flat modules)
/// and assert the claim table shape.
#[test]
pub fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Domains = Root.join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Channel =
		Root.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs");

	let Rows = EffectClaims::Fn::Fn(&Domains, &Channel)
		.expect("the effect claim table is reflected");

	assert_eq!(Rows.len(), 426, "effect claim rows");

	assert_eq!(
		Rows.iter().filter(|Each| Each.Kind == "Exact").count(),
		422,
		"exact effect claims"
	);

	let MainThread:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.Domain == "MainThread")
		.map(|Each| Each.Method.as_str())
		.collect();

	assert_eq!(MainThread.len(), 46, "MainThread effect claims");

	assert!(
		MainThread.contains(&"cancelExtensionTestRun")
			&& MainThread.contains(&"startAISettingsSearch")
			&& MainThread.contains(&"provideHover")
			&& MainThread.contains(&"prepareRename"),
		"the two live family arms and the language-feature support arms stay claimed: {MainThread:?}"
	);

	assert!(
		!MainThread.contains(&"runTests")
			&& !MainThread.contains(&"registerChatSessionContentProvider")
			&& !MainThread.contains(&"tryOpenNotebook")
			&& !MainThread.contains(&"setTunnelProvider")
			&& !MainThread.contains(&"tryInsertSnippet"),
		"refused MainThread family arms are pruned from the claim table: {MainThread:?}"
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
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect();

	assert_eq!(
		Domains.len(),
		28,
		"all 28 domain modules are reflected: {Domains:?}"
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
		Root.join("../Mountain/Configuration/Generated/Rest/EffectClaims.rs");

	let GeneratedText = std::fs::read_to_string(&Generated)
		.expect("the generated effect claims module is present");

	assert!(
		GeneratedText.contains("const ROW_DOMAIN: &[u16] = &[")
			&& GeneratedText.contains("const ROW_METHOD: &[u16] = &[")
			&& GeneratedText.contains("const ROW_KIND: &[u16] = &[")
			&& GeneratedText.contains(
				"const fn Build_Rows() -> [(&'static str, &'static str, &'static str);"
			)
			&& GeneratedText.contains(
				"pub const Rows: &[(&str, &str, &str)] = &Build_Rows();"
			)
			&& GeneratedText.contains(
				"const EXACT_METHODS: &[&'static str] = &Build_Exact();"
			)
			&& GeneratedText.contains(
				"pub fn Claims(Domain: &str) -> &'static [&'static str] {"
			),
		"the generated Claims table derives Clipboard's methods from compact Rows"
	);

	assert!(
		GeneratedText.contains(
			"pub fn Matches(Domain: &str, MethodName: &str) -> bool {"
		) && GeneratedText.contains(
			"const KIND_ITEMS: &[(&'static str, &'static str)] = &Build_Kinds();"
		) && GeneratedText.contains("const fn Build_Kinds()")
			&& GeneratedText.contains("\"Grove\"")
			&& GeneratedText.contains("\"grove:\"")
			&& GeneratedText.contains("\"Prefix\""),
		"the generated module exposes the kind-aware Grove matcher"
	);

	assert!(
		!GeneratedText.contains("\"computeFullSyntaxHighlighting\"")
			&& !GeneratedText.contains("\"tokensAtPosition\""),
		"the generated module no longer claims the retired tokenization methods"
	);

	let Configuration:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Configuration" && Each.Kind == "Exact")
		.map(|Each| Each.Method.as_str())
		.collect();

	assert_eq!(
		Configuration,
		vec![
			"$removeConfigurationOption",
			"$updateConfigurationOption",
			"Configuration.Inspect",
			"Configuration.Update",
			"config.get",
			"config.update",
			"removeConfigurationOption",
			"updateConfigurationOption"
		],
		"the switched Configuration domain keeps its generated exact claims and MainThread options"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Workspace" && Each.Method == "Workspace.SaveAll"
		}),
		"the switched Workspace domain keeps its generated exact claims: {Rows:?}"
	);

	assert!(
		Rows.iter().all(|Each| Each.Domain != "SCM"),
		"the removed SCM domain is not reflected: {Rows:?}"
	);

	let Webview:Vec<(&str, &str)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Webview")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str()))
		.collect();

	assert_eq!(
		Webview.len(),
		64,
		"Webview keeps its 64 generated exact claims"
	);

	assert!(
		Webview.contains(&("$resolveCustomEditor", "Exact"))
			&& Webview.contains(&("$createWebviewPanel", "Exact"))
			&& Webview.contains(&("webview.registerView", "Exact")),
		"the Webview domain keeps its generated exact claims: {Webview:?}"
	);

	let Terminal:Vec<(&str, &str)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Terminal")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str()))
		.collect();

	assert_eq!(
		Terminal.len(),
		73,
		"Terminal keeps its 73 generated exact claims"
	);

	assert!(
		Terminal.contains(&("$terminal:create", "Exact"))
			&& Terminal.contains(&("registerCompletionProvider", "Exact"))
			&& Terminal.contains(&("sendProcessData", "Exact")),
		"the Terminal domain keeps its generated exact claims: {Terminal:?}"
	);

	let Languages:Vec<(&str, &str)> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Languages")
		.map(|Each| (Each.Method.as_str(), Each.Kind.as_str()))
		.collect();

	assert_eq!(
		Languages,
		vec![
			("Languages.GetAll", "Exact"),
			("changeLanguage", "Exact"),
			("removeLanguageStatus", "Exact"),
			("setLanguageConfiguration", "Exact"),
			("setLanguageStatus", "Exact")
		],
		"the delegated Languages domain prunes the retired tokenization claims and keeps its current exact arms"
	);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use LibraryRest::Fact::Upstream::EffectClaims;
