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
//!   `ViewContainers`, `Languages` with their `Mimetypes`, `Grammars`,
//!   `Themes`, `Sections`) and the typed `SectionEntries` rows covering every
//!   contributes section.
//! - `MUST` classify every contributes section key through
//!   `Hosted::ExtensionManifest::ContributionSection::Enum` and refuse an
//!   unknown section or a per-section entry-count mismatch before returning
//!   rows (mechanism: `Section::Validate_Sections::Fn` over every row).
//! - The parsing, activation-event derivation, contribution row projection and
//!   inventory classification all live in `Hosted::ExtensionManifest`; this
//!   module only owns the upstream directory walk and the fact row list.
//! - `ImplicitActivationEvents` mirrors upstream `ImplicitActivationEvents`:
//!   every contributes extension point that registers an
//!   `activationEventsGenerator` yields its event (`onCommand:`, `onLanguage:`
//!   only with a language `configuration`, `onView:`, `onTerminalProfile:`,
//!   `onAuthenticationRequest:`, `onWalkthrough:`, `onCustomEditor:`,
//!   `onNotebookSerializer:`, `onRenderer:`, chat and language-model
//!   generators, and the rest of `Generator_Sections::Const`).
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
//! ## Limits
//!
//! - `Fn` returns every upstream manifest that parses, including manifests the
//!   product excludes or treats as test-only; the shipped inventory is the
//!   subset `Hosted::ExtensionManifest::Inventory::IsShippedBuiltin::Fn`
//!   accepts (see the inventory test), so contribution facts stay complete
//!   while build-time and runtime scanners share one classification.
//! - `configurationDefaults` contributes no property definition row; it is
//!   projected to its own `ConfigurationDefaults` rows and counted in
//!   `Sections`.
//! - A menu entry without a `command` (a submenu-only entry) is counted in
//!   `Sections` but produces no menu row.

/// Read every built-in extension manifest once.
pub fn Fn(
	Editor: &Path,
) -> Result<(Vec<Value>, usize, usize, Vec<String>), String> {
	let Root = Editor.join("extensions");

	let Entries = std::fs::read_dir(&Root).map_err(|Why| {
		format!("contribution manifests {}: {Why}", Root.display())
	})?;

	let mut Directories: Vec<(String, std::path::PathBuf)> = Vec::new();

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

	// Each extension manifest is independent; read and parse them concurrently
	// on the shared Hosted Rayon pool and fold in sorted directory order so
	// skipped-directory notes keep the sequential order.
	let Outcomes: Vec<Option<Value>> =
		super::Parallel_Map(&Directories, |(Name, Directory)| {
			Hosted::Scan::File::Parsed::<Result<Value, String>>(
				"contribution-manifest-json",
				&Directory.join("package.json"),
				|Text| {
					serde_json::from_str::<Value>(Text)
						.map_err(|Cause| Cause.to_string())
				},
			)
			.ok()
			.and_then(|Scanned| {
				match Scanned.as_ref() {
					Ok(Manifest) => {
						Some(Hosted::ExtensionManifest::Projection::ToFactRow::Fn(
							&Hosted::ExtensionManifest::Parse::Fn(Name, Manifest),
							Name,
						))
					},

					Err(_) => None,
				}
			})
		});

	let Scanned = Directories.len();

	let mut Rows: Vec<Value> = Vec::new();

	let mut Skipped = 0usize;

	let mut Skipped_Directories: Vec<String> = Vec::new();

	for ((Name, _), Outcome) in Directories.into_iter().zip(Outcomes) {
		match Outcome {
			Some(Row) => Rows.push(Row),

			None => {
				Skipped += 1;

				Skipped_Directories.push(Name);
			},
		}
	}

	Rows.sort_by(|A, B| {
		A["ID"].as_str().unwrap_or("").cmp(B["ID"].as_str().unwrap_or(""))
	});

	// Closed section classification and count-equality gate: every contributes
	// section key must classify and every typed section entry row must account
	// for exactly the declared section count. Unknown sections fail the fact
	// instead of disappearing from coverage.
	for Row in &Rows {
		let ID = Row["ID"].as_str().unwrap_or_default();

		let Sections: Vec<Hosted::ExtensionManifest::Row::SectionRow::Struct> =
			serde_json::from_value(Row["Sections"].clone()).map_err(|Why| {
				format!("contribution manifest {ID} sections: {Why}")
			})?;

		let Entries: Vec<Hosted::ExtensionManifest::Row::SectionEntryRow::Struct> =
			serde_json::from_value(Row["SectionEntries"].clone()).map_err(
				|Why| {
					format!("contribution manifest {ID} section entries: {Why}")
				},
			)?;

		Hosted::ExtensionManifest::Section::Validate_Sections::Fn(ID, &Sections, &Entries)?;
	}

	Ok((Rows, Scanned, Skipped, Skipped_Directories))
}

#[cfg(test)]
mod Test {
	use bbtree::unsync::BBTreeSet;
	use Hosted::ExtensionManifest::Activation::Implicit_Activation_Events::Fn as Implicit_Activation_Events;
	use Hosted::ExtensionManifest::Activation::Normalized_Activation_Events::Fn as Normalized_Activation_Events;
	use Hosted::ExtensionManifest::Generator_Sections::Const as Generator_Sections;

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
		let mut Pending = vec![Editor().join("src/vs")];

		let mut Found: BBTreeSet<String> = BBTreeSet::new();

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

					let Lines: Vec<&str> = Text.lines().collect();

					for (Index, Line) in Lines.iter().enumerate() {
						if !Line.contains("activationEventsGenerator:") {
							continue;
						}

						for Previous in Lines[..Index].iter().rev() {
							if let Some(Rest) =
								Previous.split("extensionPoint:").nth(1)
							{
								let Trimmed = Rest.trim_start();

								if let Some(Key) = Trimmed
									.strip_prefix('\'')
									.or_else(|| Trimmed.strip_prefix('"'))
									.and_then(|Each| {
										Each.split(|Character| {
											Character == '\''
												|| Character == '"'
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

		let Declared: BBTreeSet<String> =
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

		let mut Directories: Vec<String> = std::fs::read_dir(&Root)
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
				let Some(ID) = Profile
					.as_str()
					.or_else(|| Profile.get("id").and_then(Value::as_str))
				else {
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

	#[test]
	fn shipped_builtin_inventory_matches_build_time_and_runtime_policy() {
		let Editor = Editor();

		let Root = Editor.join("extensions");

		let (Rows, ..) = Fn(&Editor).expect("scan built-in manifests");

		let Excluded = crate::Artifact::Server::Candidate::Excluded::Fn();

		let Deny = Common::Probe::ExtensionScan::Deny::DenyList::Const;

		let TestOnly =
			Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const;

		// Build-time fact rows filtered by the one shipped-builtin predicate.
		let Shipped: Vec<&Value> = Rows
			.iter()
			.filter(|Each| {
				Hosted::ExtensionManifest::Inventory::IsShippedBuiltin::Fn(
					Each["Directory"].as_str().unwrap_or_default(),
					&Excluded,
					Deny,
					TestOnly,
				)
			})
			.collect();

		let mut Shipped_IDs: Vec<String> = Shipped
			.iter()
			.map(|Each| Each["ID"].as_str().unwrap_or_default().to_string())
			.collect();

		Shipped_IDs.sort();

		// Runtime scan policy (Test disabled): the same deny, test-only and
		// exclusion rules over the same upstream tree.
		let mut Runtime_IDs: Vec<String> = Vec::new();

		for Entry in
			std::fs::read_dir(&Root).expect("extensions root").flatten()
		{
			if !Entry.path().is_dir() {
				continue;
			}

			let Some(Name) = Entry.file_name().into_string().ok() else {
				continue;
			};

			if !Hosted::ExtensionManifest::Inventory::IsShippedBuiltin::Fn(
				&Name, &Excluded, Deny, TestOnly,
			) {
				continue;
			}

			let Ok(Text) =
				std::fs::read_to_string(Entry.path().join("package.json"))
			else {
				continue;
			};

			let Ok(Manifest) = serde_json::from_str::<Value>(&Text) else {
				continue;
			};

			Runtime_IDs
				.push(Hosted::ExtensionManifest::Parse::Fn(&Name, &Manifest).ID);
		}

		Runtime_IDs.sort();

		assert_eq!(Shipped_IDs, Runtime_IDs);

		let mut Row_IDs: Vec<String> = Rows
			.iter()
			.map(|Each| Each["ID"].as_str().unwrap_or_default().to_string())
			.collect();

		Row_IDs.sort();

		Row_IDs.dedup();

		assert_eq!(Row_IDs.len(), Rows.len(), "fact rows carry unique IDs");

		assert!(
			Shipped_IDs.iter().all(|ID| Row_IDs.contains(ID)),
			"every shipped built-in comes from the fact scan"
		);

		for Excluded_Name in &Excluded {
			assert!(
				!Shipped_IDs.iter().any(|ID| ID == Excluded_Name),
				"excluded built-in {Excluded_Name} must not ship"
			);
		}

		for Test_Name in TestOnly {
			assert!(
				!Shipped_IDs.iter().any(|ID| ID == Test_Name),
				"test-only extension {Test_Name} must not ship with Test disabled"
			);
		}

		let Product: Value = serde_json::from_str(
			&std::fs::read_to_string(Editor.join("product.json"))
				.expect("product.json"),
		)
		.expect("parse product.json");

		let Pinned: Vec<String> = Product["builtInExtensions"]
			.as_array()
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Each| {
						Each["name"].as_str().map(str::to_string)
					})
					.collect()
			})
			.unwrap_or_default();

		assert!(
			!Pinned.is_empty(),
			"product.json pins at least one built-in extension"
		);

		for Name in &Pinned {
			assert!(
				Root.join(Name).join("package.json").is_file(),
				"pinned built-in {Name} resolves under the upstream extensions tree"
			);

			assert!(
				!Shipped_IDs.contains(Name),
				"pinned built-in {Name} is distinct from the scanned extension tree"
			);
		}

		for Name in TestOnly {
			if Root.join(Name).join("package.json").is_file()
				&& !Excluded.iter().any(|Each| Each == Name)
			{
				assert!(
					!Shipped_IDs.contains(&Name.to_string()),
					"admitted test-only extension {Name} must not ship with Test disabled"
				);
			}
		}

		// Mountain's runtime policy wrappers read these same Common constants.
		assert_eq!(Deny, Common::Probe::ExtensionScan::Deny::DenyList::Const);

		assert_eq!(
			TestOnly,
			Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const
		);
	}

	#[test]
	fn parallel_manifest_scan_matches_repeated_and_concurrent_results() {
		let Editor = std::env::temp_dir().join(format!(
			"land-contribution-manifests-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Editor);

		let Extensions = Editor.join("extensions");

		std::fs::create_dir_all(Extensions.join("ExtA")).expect("create ExtA");

		std::fs::create_dir_all(Extensions.join("ExtB")).expect("create ExtB");

		std::fs::create_dir_all(Extensions.join("ExtC")).expect("create ExtC");

		std::fs::write(
			Extensions.join("ExtA/package.json"),

			r#"{"name":"ext-a","publisher":"test","version":"1.0.0","contributes":{"commands":[{"command":"test.alpha","title":"Alpha"}]}}"#,
		)
		.expect("write ExtA manifest");

		std::fs::write(Extensions.join("ExtB/package.json"), "{ not json")
			.expect("write ExtB manifest");

		let Sequential = super::Fn(&Editor).expect("sequential manifests");

		assert_eq!(Sequential.1, 3, "three extension directories scanned");

		assert_eq!(
			Sequential.2, 2,
			"invalid and missing manifests are skipped"
		);

		assert_eq!(
			Sequential.3,
			vec![String::from("ExtB"), String::from("ExtC")],
			"skipped directories keep sorted directory order"
		);

		assert_eq!(Sequential.0.len(), 1, "one valid manifest row");

		let Concurrent: Vec<_> = std::thread::scope(|Scope| {
			let Handles: Vec<_> =
				(0..4).map(|_| Scope.spawn(|| super::Fn(&Editor))).collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("manifest worker"))
				.collect()
		});

		for Each in Concurrent {
			assert_eq!(
				Each.expect("concurrent manifests"),
				Sequential,
				"concurrent manifest scan equals the sequential pass"
			);
		}

		let _ = std::fs::remove_dir_all(&Editor);
	}

	#[test]
	fn theme_contributions_carry_manifest_identity_localized_label_and_ui_theme()
	 {
		let (Rows, ..) =
			Fn(&Editor()).expect("scan built-in extension manifests");

		let Defaults = Rows
			.iter()
			.find(|Each| Each["Directory"].as_str() == Some("theme-defaults"))
			.expect("theme-defaults manifest row");

		let Themes =
			Defaults["Themes"].as_array().expect("theme-defaults Themes array");

		let Dark = Themes
			.iter()
			.find(|Each| Each["ID"].as_str() == Some("Dark 2026"))
			.expect("Dark 2026 theme row");

		assert_eq!(Dark["Kind"].as_str(), Some("theme"));

		assert_eq!(Dark["Label"].as_str(), Some("%dark2026ThemeLabel%"));

		assert_eq!(Dark["UITheme"].as_str(), Some("vs-dark"));

		assert_eq!(Dark["Path"].as_str(), Some("./themes/2026-dark.json"));

		// Non-default built-in themes are part of the same fact; the Mountain
		// themes:list handler reads every Kind == "theme" row from it.
		let Abyss = Rows
			.iter()
			.find(|Each| Each["Directory"].as_str() == Some("theme-abyss"))
			.expect("theme-abyss manifest row");

		let Themes =
			Abyss["Themes"].as_array().expect("theme-abyss Themes array");

		assert!(Themes.iter().any(|Each| {
			Each["ID"].as_str() == Some("Abyss")
				&& Each["Kind"].as_str() == Some("theme")
				&& Each["UITheme"].as_str() == Some("vs-dark")
		}));
	}
}

use std::path::Path;

use serde_json::{Value, json};
