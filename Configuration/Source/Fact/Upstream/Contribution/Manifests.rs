//! # Fact::Upstream::Contribution::Manifests: built-in extension contributions
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<(Vec<Value>, usize, usize, Vec<String>), String>`:
//!   reads every `extensions/*/package.json` once and returns the extension
//!   rows, the scanned directory count, the skipped manifest count and the
//!   skipped directory names.
//! - Each row carries identity (`ID`, `Directory`, `Version`, `Main`,
//!   `Browser`), declaration fields (`ActivationEvents`,
//!   `ExtensionDependencies`, `ExtensionPack`, `EnabledAPIProposals`), the
//!   normalized activation-event projection (`ImplicitActivationEvents` and
//!   `NormalizedActivationEvents`) and the typed `contributes` projections
//!   (`Commands`, `Menus`, `Keybindings`, `Configurations`, `Views`,
//!   `ViewContainers`, `Languages`, `Grammars`, `Themes`, `Sections`). Each
//!   `Languages` row carries `ID`, `Aliases`, `Extensions`, `Filenames` and
//!   `FilenamePatterns` so language-association derivations can consume the
//!   manifest facts without re-reading `package.json`.
//! - `ImplicitActivationEvents` mirrors upstream `ImplicitActivationEvents`:
//!   every contributes extension point that registers an
//!   `activationEventsGenerator` yields its event (`onCommand:`, `onLanguage:`
//!   only with a language `configuration`, `onView:`, `onTerminalProfile:`,
//!   `onAuthenticationRequest:`, `onWalkthrough:`, `onCustomEditor:`,
//!   `onNotebookSerializer:`, `onRenderer:`, chat and language-model
//!   generators, and the rest of `Generator_Sections`).
//!   `NormalizedActivationEvents` is the sorted union of the declared events
//!   (with `onUri` rewritten to `onUri:<lowercase extension id>`) and the
//!   implicit events; both are empty when the manifest has neither `main` nor
//!   `browser`, matching `ImplicitActivationEventsImpl._readActivationEvents`.
//! - `SkippedDirectories` names the scanned directories that carry no readable
//!   `package.json` (for example the upstream types-only `types` directory), so
//!   the inventory count `Scanned == Rows.len() + Skipped` is auditable.
//! - Refuses a missing extensions root with `Err` naming the path; a directory
//!   without a readable or parseable manifest is counted as skipped.
//!
//! ## Configuration schema rows
//!
//! - Each `Configurations` row carries `Key` and `Type` plus the schema fields
//!   the manifest declares: `Default`, `Description`, `Enum`, `Items`,
//!   `MarkdownDescription`, `Scope` and `Tags`. `Default` is absent (not
//!   `null`) when the schema declares no default.
//! - Each `ConfigurationDefaults` row is `{Key, Value}` from
//!   `contributes.configurationDefaults`, sorted by `Key`.
//!
//! ## Limits
//!
//! - `configurationDefaults` contributes no property definition row; it is
//!   projected to its own `ConfigurationDefaults` rows and counted in
//!   `Sections`.
//! - A menu entry without a `command` (a submenu-only entry) is counted in
//!   `Sections` but produces no menu row.

use std::path::Path;

use serde_json::{Map, Value, json};

fn Text(Value:&Value, Key:&str) -> Option<String> {
	Value
		.get(Key)
		.and_then(|Each| Each.as_str())
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
}

fn Strings(Value:&Value, Key:&str) -> Vec<String> {
	let mut Out:Vec<String> = Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default();

	Out.sort();

	Out.dedup();

	Out
}

fn Object<'a>(Value:&'a Value, Key:&str) -> Option<&'a Map<String, Value>> {
	Value.get(Key).and_then(|Each| Each.as_object())
}

fn Array<'a>(Value:&'a Value, Key:&str) -> &'a [Value] {
	Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(Vec::as_slice)
		.unwrap_or(&[])
}

/// The contributes sections whose upstream extension point registers an
/// `activationEventsGenerator` (`ImplicitActivationEvents.register`).
pub const Generator_Sections:&[&str] = &[
	"authentication",
	"chatContext",
	"chatOutputRenderers",
	"chatParticipants",
	"chatSessions",
	"commands",
	"customEditors",
	"debugVisualizers",
	"languageModelChatProviders",
	"languageModelTools",
	"languages",
	"linkPresentationProviders",
	"mcpServerDefinitionProviders",
	"notebookRenderer",
	"notebooks",
	"taskDefinitions",
	"terminal",
	"terminalQuickFixes",
	"views",
	"walkthroughs",
];

/// Whether the manifest has a runnable entry (`main` or `browser`). Upstream
/// returns no activation events at all when both are absent.
fn Runnable(Manifest:&Value) -> bool {
	["main", "browser"].iter().any(|Key| {
		Manifest.get(*Key).map(|Each| !Each.is_null()).unwrap_or(false)
	})
}

/// `<Prefix><Field>` for every array entry of `Section` whose field is a
/// non-empty string.
fn Event_Strings(
	Contributes:&Value,

	Section:&str,

	Field:&str,

	Prefix:&str,
) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Entry in Array(Contributes, Section) {
		if let Some(Value) = Text(Entry, Field) {
			Out.push(format!("{Prefix}{Value}"));
		}
	}

	Out
}

/// Derive the implicit activation events from one manifest's `contributes`,
/// following upstream's registered generators and the `main`/`browser` gate.
pub fn Implicit_Activation_Events(Manifest:&Value) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	if !Runnable(Manifest) {
		return Out;
	}

	let Contributes_Value = Manifest.get("contributes").unwrap_or(&Value::Null);

	for (Section, Field, Prefix) in [
		("commands", "command", "onCommand:"),
		("authentication", "id", "onAuthenticationRequest:"),
		("walkthroughs", "id", "onWalkthrough:"),
		("customEditors", "viewType", "onCustomEditor:"),
		("debugVisualizers", "id", "onDebugVisualizer:"),
		("terminalQuickFixes", "id", "onTerminalQuickFixRequest:"),
		("taskDefinitions", "type", "onTaskType:"),
		("notebooks", "type", "onNotebookSerializer:"),
		("notebookRenderer", "id", "onRenderer:"),
		("chatOutputRenderers", "viewType", "onChatOutputRenderer:"),
		("chatParticipants", "id", "onChatParticipant:"),
		("chatSessions", "type", "onChatSession:"),
		("chatContext", "id", "onChatContextProvider:"),
		(
			"languageModelChatProviders",
			"vendor",
			"onLanguageModelChatProvider:",
		),
		("languageModelTools", "name", "onLanguageModelTool:"),
		("mcpServerDefinitionProviders", "id", "onMcpCollection:"),
		("linkPresentationProviders", "id", "onLinkPresentation:"),
	] {
		Out.extend(Event_Strings(Contributes_Value, Section, Field, Prefix));
	}

	// Languages activate only when they also contribute a `configuration`.
	for Entry in Array(Contributes_Value, "languages") {
		let Configured = Entry
			.get("configuration")
			.map(|Each| {
				!Each.is_null()
					&& !Each.as_str().map(str::is_empty).unwrap_or(false)
			})
			.unwrap_or(false);

		if let (Some(ID), true) = (Text(Entry, "id"), Configured) {
			Out.push(format!("onLanguage:{ID}"));
		}
	}

	// Views are grouped by container: contributes.views.<container>[].id.
	if let Some(Value::Object(Groups)) = Contributes_Value.get("views") {
		for Items in Groups.values() {
			for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[]) {
				if let Some(ID) = Text(Entry, "id") {
					Out.push(format!("onView:{ID}"));
				}
			}
		}
	}

	// Terminal profiles live under contributes.terminal.profiles[].id; the
	// terminal contribution may be a single object or an array of them.
	let Terms:Vec<&Value> = match Contributes_Value.get("terminal") {
		Some(Value::Array(Items)) => Items.iter().collect(),

		Some(Node @ Value::Object(_)) => vec![Node],

		_ => Vec::new(),
	};

	for Term in Terms {
		for Profile in Array(Term, "profiles") {
			let ID = Profile
				.as_str()
				.map(str::to_string)
				.or_else(|| Text(Profile, "id"));

			if let Some(ID) = ID {
				Out.push(format!("onTerminalProfile:{ID}"));
			}
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Declared events (with `onUri` rewritten to the extension-scoped form) plus
/// the implicit events, sorted and deduplicated. Empty when the manifest has
/// neither `main` nor `browser`, matching upstream's reader.
pub fn Normalized_Activation_Events(
	ID:&str,

	Manifest:&Value,

	Implicit:&[String],
) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	if !Runnable(Manifest) {
		return Out;
	}

	for Event in Strings(Manifest, "activationEvents") {
		if Event == "onUri" {
			Out.push(format!("onUri:{}", ID.to_ascii_lowercase()));
		} else {
			Out.push(Event);
		}
	}

	Out.extend(Implicit.iter().cloned());

	Out.sort();

	Out.dedup();

	Out
}

/// One extension manifest's contribution rows.
fn Row(Directory:&str, Manifest:&Value) -> Value {
	let Publisher = Text(Manifest, "publisher").unwrap_or_else(|| {
		Directory.split('.').next().unwrap_or("unknown").to_string()
	});

	let Name = Text(Manifest, "name").unwrap_or_else(|| Directory.to_string());

	let Version =
		Text(Manifest, "version").unwrap_or_else(|| "0.0.0".to_string());

	let ID = format!("{Publisher}.{Name}");

	let Contributes = Object(Manifest, "contributes");

	let Null_Value = Value::Null;

	let Contributes_Value = Manifest.get("contributes").unwrap_or(&Null_Value);

	let mut Commands:Vec<String> = Vec::new();

	let mut Menus:Vec<Value> = Vec::new();

	let mut Keybindings:Vec<Value> = Vec::new();

	let mut ConfigurationDefaults:Vec<Value> = Vec::new();

	let mut Configurations:Vec<Value> = Vec::new();

	let mut Views:Vec<Value> = Vec::new();

	let mut ViewContainers:Vec<Value> = Vec::new();

	let mut Languages:Vec<Value> = Vec::new();

	let mut Grammars:Vec<Value> = Vec::new();

	let mut Themes:Vec<Value> = Vec::new();

	let mut Sections:Vec<Value> = Vec::new();

	if let Some(Map) = Contributes {
		for (Section, Value) in Map {
			let Count = match Value {
				Value::Array(Items) => Items.len(),

				Value::Object(Entries) => Entries.len(),

				_ => 1,
			};

			Sections.push(json!({"Count": Count, "Name": Section}));
		}

		for Entry in Array(Contributes_Value, "commands") {
			if let Some(Command) = Text(Entry, "command") {
				Commands.push(Command);
			}
		}

		if let Some(Value::Object(Groups)) =
			Manifest.pointer("/contributes/menus")
		{
			for (Menu, Items) in Groups {
				for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[])
				{
					let Some(Command) = Text(Entry, "command") else {
						continue;
					};

					Menus.push(json!({
						"Command": Command,
						"Group": Text(Entry, "group").unwrap_or_default(),
						"Menu": Menu,
						"When": Text(Entry, "when").unwrap_or_default(),
					}));
				}
			}
		}

		for Entry in Array(Contributes_Value, "keybindings") {
			let Some(Command) = Text(Entry, "command") else {
				continue;
			};

			let When = Text(Entry, "when").unwrap_or_default();

			for (Platform, Field) in [
				("", "key"),
				("mac", "mac"),
				("linux", "linux"),
				("win", "win"),
			] {
				if let Some(Key) = Text(Entry, Field) {
					Keybindings.push(json!({
						"Command": Command,
						"Key": Key,
						"Platform": Platform,
						"When": When,
					}));
				}
			}
		}

		let mut Nodes:Vec<&Value> = Vec::new();

		match Manifest.pointer("/contributes/configuration") {
			Some(Value::Array(Items)) => Nodes.extend(Items.iter()),

			Some(Node @ Value::Object(_)) => Nodes.push(Node),

			_ => {},
		}

		for Node in Nodes {
			if let Some(Properties) =
				Node.get("properties").and_then(Value::as_object)
			{
				for (Key, Property) in Properties {
					let Type = Property
						.get("type")
						.and_then(|Each| {
							Each.as_str().map(str::to_string).or_else(|| {
								Each.as_array()
									.and_then(|Items| Items.first())
									.and_then(Value::as_str)
									.map(str::to_string)
							})
						})
						.unwrap_or_default();

					let mut Row = Map::new();

					Row.insert(String::from("Key"), json!(Key));

					Row.insert(String::from("Type"), json!(Type));

					if let Some(Default) = Property.get("default") {
						Row.insert(String::from("Default"), Default.clone());
					}

					for (Field, Name) in [
						("Description", "description"),
						("MarkdownDescription", "markdownDescription"),
						("Scope", "scope"),
					] {
						if let Some(Text_Value) = Text(Property, Name) {
							Row.insert(String::from(Field), json!(Text_Value));
						}
					}

					for (Field, Name) in [("Enum", "enum"), ("Tags", "tags")] {
						if let Some(Items) =
							Property.get(Name).and_then(Value::as_array)
						{
							Row.insert(String::from(Field), json!(Items));
						}
					}

					if let Some(Items) = Property.get("items") {
						Row.insert(String::from("Items"), Items.clone());
					}

					Configurations.push(Value::Object(Row));
				}
			}
		}

		if let Some(Value::Object(Defaults)) =
			Manifest.pointer("/contributes/configurationDefaults")
		{
			for (Key, Value) in Defaults {
				ConfigurationDefaults.push(json!({"Key": Key, "Value": Value}));
			}
		}

		if let Some(Value::Object(Containers)) =
			Manifest.pointer("/contributes/viewsContainers")
		{
			for (Location, Items) in Containers {
				for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[])
				{
					let Some(ID) = Text(Entry, "id") else {
						continue;
					};

					ViewContainers.push(json!({
						"ID": ID,
						"Location": Location,
						"Title": Text(Entry, "title").unwrap_or_default(),
					}));
				}
			}
		}

		if let Some(Value::Object(Groups)) =
			Manifest.pointer("/contributes/views")
		{
			for (Container, Items) in Groups {
				for Entry in Items.as_array().map(Vec::as_slice).unwrap_or(&[])
				{
					let Some(ID) = Text(Entry, "id") else {
						continue;
					};

					Views.push(json!({
						"Container": Container,
						"ID": ID,
						"Name": Text(Entry, "name").unwrap_or_default(),
						"When": Text(Entry, "when").unwrap_or_default(),
					}));
				}
			}
		}

		for Entry in Array(Contributes_Value, "languages") {
			let Some(ID) = Text(Entry, "id") else {
				continue;
			};

			Languages.push(json!({
				"Aliases": Strings(Entry, "aliases"),
				"Extensions": Strings(Entry, "extensions"),
				"FilenamePatterns": Strings(Entry, "filenamePatterns"),
				"Filenames": Strings(Entry, "filenames"),
				"ID": ID,
			}));
		}

		for Entry in Array(Contributes_Value, "grammars") {
			let Language = Text(Entry, "language").unwrap_or_default();

			let Scope = Text(Entry, "scopeName").unwrap_or_default();

			let Path = Text(Entry, "path").unwrap_or_default();

			if Language.is_empty() && Scope.is_empty() && Path.is_empty() {
				continue;
			}

			Grammars.push(json!({
				"Language": Language,
				"Path": Path,
				"ScopeName": Scope,
			}));
		}

		for (Kind, Section) in [
			("theme", "themes"),
			("iconTheme", "iconThemes"),
			("productIconTheme", "productIconThemes"),
		] {
			for Entry in Array(Contributes_Value, Section) {
				let ID = Text(Entry, "id").unwrap_or_else(|| {
					Text(Entry, "label").unwrap_or_default()
				});

				Themes.push(json!({
					"ID": ID,
					"Kind": Kind,
					"Label": Text(Entry, "label").unwrap_or_default(),
					"Path": Text(Entry, "path").unwrap_or_default(),
					"UITheme": Text(Entry, "uiTheme").unwrap_or_default(),
				}));
			}
		}
	}

	Commands.sort();

	Commands.dedup();

	Sections.sort_by(|A, B| {
		A["Name"].as_str().unwrap_or("").cmp(B["Name"].as_str().unwrap_or(""))
	});

	Configurations.sort_by(|A, B| {
		A["Key"].as_str().unwrap_or("").cmp(B["Key"].as_str().unwrap_or(""))
	});

	ConfigurationDefaults.sort_by(|A, B| {
		A["Key"].as_str().unwrap_or("").cmp(B["Key"].as_str().unwrap_or(""))
	});

	let Enabled:Vec<String> = match Manifest.get("enabledApiProposals") {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		},

		Some(Value::Object(Map)) => Map.keys().cloned().collect(),

		_ => Vec::new(),
	};

	let mut Enabled = Enabled;

	Enabled.sort();

	Enabled.dedup();

	let Implicit = Implicit_Activation_Events(Manifest);

	let Normalized = Normalized_Activation_Events(&ID, Manifest, &Implicit);

	json!({
		"ActivationEvents": Strings(Manifest, "activationEvents"),
		"Browser": Text(Manifest, "browser").unwrap_or_default(),
		"Commands": Commands,
		"ConfigurationDefaults": ConfigurationDefaults,
		"Configurations": Configurations,
		"Directory": Directory,
		"EnabledAPIProposals": Enabled,
		"ExtensionDependencies": Strings(Manifest, "extensionDependencies"),
		"ExtensionPack": Strings(Manifest, "extensionPack"),
		"Grammars": Grammars,
		"ID": ID,
		"ImplicitActivationEvents": Implicit,
		"Keybindings": Keybindings,
		"Languages": Languages,
		"Main": Text(Manifest, "main").unwrap_or_default(),
		"Menus": Menus,
		"NormalizedActivationEvents": Normalized,
		"Sections": Sections,
		"Themes": Themes,
		"Version": Version,
		"ViewContainers": ViewContainers,
		"Views": Views,
	})
}

/// Read every built-in extension manifest once.
pub fn Fn(
	Editor:&Path,
) -> Result<(Vec<Value>, usize, usize, Vec<String>), String> {
	let Root = Editor.join("extensions");

	let Entries = std::fs::read_dir(&Root).map_err(|Why| {
		format!("contribution manifests {}: {Why}", Root.display())
	})?;

	let mut Directories:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Some(Name) = Directory
			.file_name()
			.and_then(|Each| Each.to_str())
			.map(str::to_string)
		else {
			continue;
		};

		if Name.starts_with('.') || Name == "node_modules" {
			continue;
		}

		Directories.push((Name, Directory));
	}

	Directories.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Rows:Vec<Value> = Vec::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	let mut Skipped_Directories:Vec<String> = Vec::new();

	for (Name, Directory) in Directories {
		Scanned += 1;

		let Manifest = std::fs::read_to_string(Directory.join("package.json"))
			.ok()
			.and_then(|Text| serde_json::from_str::<Value>(&Text).ok());

		match Manifest {
			Some(Manifest) => Rows.push(Row(&Name, &Manifest)),

			None => {
				Skipped += 1;

				Skipped_Directories.push(Name);
			},
		}
	}

	Rows.sort_by(|A, B| {
		A["ID"].as_str().unwrap_or("").cmp(B["ID"].as_str().unwrap_or(""))
	});

	Ok((Rows, Scanned, Skipped, Skipped_Directories))
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn derives_implicit_events_from_every_generator_section() {
		let Manifest = json!({
			"activationEvents": ["onUri", "onDebugResolve:node"],
			"contributes": {
				"authentication": [{"id": "auth.a"}],
				"chatContext": [{"id": "chat.context"}],
				"chatOutputRenderers": [{"viewType": "chat.output"}],
				"chatParticipants": [{"id": "chat.participant"}],
				"chatSessions": [{"type": "chat.session"}],
				"commands": [{"command": "test.cmd"}],
				"customEditors": [{"viewType": "editor.custom"}],
				"debugVisualizers": [{"id": "debug.visualizer"}],
				"languageModelChatProviders": [{"vendor": "vendor.a"}],
				"languageModelTools": [{"name": "tool.a"}],
				"languages": [
					{"configuration": "./language-configuration.json", "id": "lang.configured"},
					{"id": "lang.bare"}
				],
				"linkPresentationProviders": [{"id": "link.a"}],
				"mcpServerDefinitionProviders": [{"id": "mcp.a"}],
				"notebookRenderer": [{"id": "renderer.a"}],
				"notebooks": [{"type": "notebook.a"}],
				"taskDefinitions": [{"type": "task.a"}],
				"terminal": {
					"profiles": [
						{"id": "extension.js-debug.debugTerminal"},
						{"title": "missing id"}
					]
				},
				"terminalQuickFixes": [{"id": "quickfix.a"}],
				"views": {"explorer": [{"id": "view.a"}]},
				"walkthroughs": [{"id": "walkthrough.a"}]
			},
			"main": "./out/main.js",
			"name": "ext",
			"publisher": "test"
		});

		let Implicit = Implicit_Activation_Events(&Manifest);

		for Event in [
			"onAuthenticationRequest:auth.a",
			"onChatContextProvider:chat.context",
			"onChatOutputRenderer:chat.output",
			"onChatParticipant:chat.participant",
			"onChatSession:chat.session",
			"onCommand:test.cmd",
			"onCustomEditor:editor.custom",
			"onDebugVisualizer:debug.visualizer",
			"onLanguageModelChatProvider:vendor.a",
			"onLanguageModelTool:tool.a",
			"onLanguage:lang.configured",
			"onLinkPresentation:link.a",
			"onMcpCollection:mcp.a",
			"onRenderer:renderer.a",
			"onNotebookSerializer:notebook.a",
			"onTaskType:task.a",
			"onTerminalProfile:extension.js-debug.debugTerminal",
			"onTerminalQuickFixRequest:quickfix.a",
			"onView:view.a",
			"onWalkthrough:walkthrough.a",
		] {
			assert!(
				Implicit.iter().any(|Each| Each == Event),
				"missing implicit event {Event}"
			);
		}

		assert!(
			!Implicit.iter().any(|Each| Each == "onLanguage:lang.bare"),
			"a language without `configuration` has no implicit activation event"
		);

		let Normalized =
			Normalized_Activation_Events("test.ext", &Manifest, &Implicit);

		assert!(Normalized.iter().any(|Each| Each == "onUri:test.ext"));

		assert!(Normalized.iter().any(|Each| Each == "onDebugResolve:node"));

		assert!(Normalized.iter().any(|Each| {
			Each == "onTerminalProfile:extension.js-debug.debugTerminal"
		}));
	}

	#[test]
	fn non_runnable_manifests_have_no_activation_events() {
		let Manifest = json!({
			"activationEvents": ["*"],
			"contributes": {
				"commands": [{"command": "test.cmd"}],
				"terminal": {"profiles": [{"id": "profile.a"}]}
			},
			"name": "declarative",
			"publisher": "test"
		});

		assert!(Implicit_Activation_Events(&Manifest).is_empty());

		assert!(
			Normalized_Activation_Events(
				"test.declarative",
				&Manifest,
				&Implicit_Activation_Events(&Manifest)
			)
			.is_empty()
		);
	}

	fn Editor() -> std::path::PathBuf {
		std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../../Dependency/Microsoft/Dependency/Editor")
	}

	#[test]
	fn generator_sections_cover_every_upstream_activation_events_generator() {
		let Source = Editor().join("src/vs");

		let mut Pending = vec![Source];

		let mut Found:std::collections::BTreeSet<String> =
			std::collections::BTreeSet::new();

		while let Some(Directory) = Pending.pop() {
			let Ok(Entries) = std::fs::read_dir(&Directory) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					Pending.push(Path);
				} else if Path.extension().and_then(|Each| Each.to_str())
					== Some("ts")
				{
					let Ok(Text) = std::fs::read_to_string(&Path) else {
						continue;
					};

					let Lines:Vec<&str> = Text.lines().collect();

					for (Index, Line) in Lines.iter().enumerate() {
						if !Line.contains("activationEventsGenerator:") {
							continue;
						}

						for Previous in Lines[..Index].iter().rev() {
							if let Some(Rest) =
								Previous.split("extensionPoint:").nth(1)
							{
								let Trimmed = Rest.trim_start();

								let Quoted = Trimmed
									.strip_prefix('\'')
									.or_else(|| Trimmed.strip_prefix('"'));

								if let Some(Key) = Quoted.and_then(|Each| {
									Each.split(|Character| {
										Character == '\'' || Character == '"'
									})
									.next()
								}) {
									Found.insert(Key.to_string());

									break;
								}
							}
						}
					}
				}
			}
		}

		let Declared:std::collections::BTreeSet<String> =
			Generator_Sections.iter().map(|Each| Each.to_string()).collect();

		assert_eq!(
			Found, Declared,
			"Rest must cover every upstream implicit activation-event generator"
		);
	}

	#[test]
	fn inventory_counts_and_terminal_profiles_match_the_manifests() {
		let Editor = Editor();

		let Root = Editor.join("extensions");

		let (Rows, Scanned, Skipped, Skipped_Directories) =
			Fn(&Editor).expect("scan built-in extension manifests");

		let mut Directories:Vec<String> = std::fs::read_dir(&Root)
			.expect("extensions root")
			.flatten()
			.filter(|Entry| Entry.path().is_dir())
			.filter_map(|Entry| Entry.file_name().into_string().ok())
			.filter(|Name| !Name.starts_with('.') && Name != "node_modules")
			.collect();

		Directories.sort();

		assert_eq!(Scanned, Directories.len());

		assert_eq!(Rows.len() + Skipped, Scanned);

		assert_eq!(Skipped_Directories.len(), Skipped);

		let With_Manifest = Directories
			.iter()
			.filter(|Name| Root.join(Name).join("package.json").is_file())
			.count();

		assert_eq!(Rows.len(), With_Manifest);

		assert_eq!(Skipped, Directories.len() - With_Manifest);

		let mut Terminal_Profiles = 0usize;

		for Name in &Directories {
			let Ok(Text) =
				std::fs::read_to_string(Root.join(Name).join("package.json"))
			else {
				continue;
			};

			let Ok(Manifest) = serde_json::from_str::<Value>(&Text) else {
				continue;
			};

			let Some(Profiles) = Manifest
				.pointer("/contributes/terminal/profiles")
				.and_then(Value::as_array)
			else {
				continue;
			};

			let Row = Rows
				.iter()
				.find(|Each| Each["Directory"].as_str() == Some(Name.as_str()))
				.expect("manifest row for terminal profiles");

			let Events = Row["ImplicitActivationEvents"]
				.as_array()
				.expect("implicit activation events row");

			for Profile in Profiles {
				let ID = Profile
					.as_str()
					.or_else(|| Profile.get("id").and_then(Value::as_str));

				let Some(ID) = ID else {
					continue;
				};

				Terminal_Profiles += 1;

				let Event = format!("onTerminalProfile:{ID}");

				assert!(
					Events
						.iter()
						.any(|Each| Each.as_str() == Some(Event.as_str())),
					"{} must derive {Event} from its manifest",
					Name
				);
			}
		}

		assert!(
			Terminal_Profiles > 0,
			"the pinned editor contributes at least one terminal profile"
		);
	}
}
