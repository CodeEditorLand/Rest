//! # Fact::Upstream::Contribution::Manifests: built-in extension contributions
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<(Vec<Value>, usize, usize), String>`: reads every
//!   `extensions/*/package.json` once and returns the extension rows, the
//!   scanned directory count and the skipped manifest count.
//! - Each row carries identity (`ID`, `Directory`, `Version`, `Main`,
//!   `Browser`), declaration fields (`ActivationEvents`,
//!   `ExtensionDependencies`, `ExtensionPack`, `EnabledAPIProposals`) and the
//!   typed `contributes` projections (`Commands`, `Menus`, `Keybindings`,
//!   `Configurations`, `Views`, `ViewContainers`, `Languages`, `Grammars`,
//!   `Themes`, `Sections`). Each `Languages` row carries `ID`, `Aliases`,
//!   `Extensions`, `Filenames` and `FilenamePatterns` so language-association
//!   derivations can consume the manifest facts without re-reading
//!   `package.json`.
//! - Refuses a missing extensions root with `Err` naming the path; a directory
//!   without a readable or parseable manifest is counted as skipped.
//!
//! ## Limits
//!
//! - `configurationDefaults` contributes no definition row; its section is
//!   counted in `Sections` only.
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

					Configurations.push(json!({"Key": Key, "Type": Type}));
				}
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

	json!({
		"ActivationEvents": Strings(Manifest, "activationEvents"),
		"Browser": Text(Manifest, "browser").unwrap_or_default(),
		"Commands": Commands,
		"Configurations": Configurations,
		"Directory": Directory,
		"EnabledAPIProposals": Enabled,
		"ExtensionDependencies": Strings(Manifest, "extensionDependencies"),
		"ExtensionPack": Strings(Manifest, "extensionPack"),
		"Grammars": Grammars,
		"ID": ID,
		"Keybindings": Keybindings,
		"Languages": Languages,
		"Main": Text(Manifest, "main").unwrap_or_default(),
		"Menus": Menus,
		"Sections": Sections,
		"Themes": Themes,
		"Version": Version,
		"ViewContainers": ViewContainers,
		"Views": Views,
	})
}

/// Read every built-in extension manifest once.
pub fn Fn(Editor:&Path) -> Result<(Vec<Value>, usize, usize), String> {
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

	for (Name, Directory) in Directories {
		Scanned += 1;

		let Manifest = std::fs::read_to_string(Directory.join("package.json"))
			.ok()
			.and_then(|Text| serde_json::from_str::<Value>(&Text).ok());

		match Manifest {
			Some(Manifest) => Rows.push(Row(&Name, &Manifest)),

			None => Skipped += 1,
		}
	}

	Rows.sort_by(|A, B| {
		A["ID"].as_str().unwrap_or("").cmp(B["ID"].as_str().unwrap_or(""))
	});

	Ok((Rows, Scanned, Skipped))
}
