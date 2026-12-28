//! # Fact::Upstream::Contribution::Source: source-declared contribution rows
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Value, String>`: returns the `ConfigurationKeys`,
//!   `Views`, `ViewContainers`, `ContextKeys`, `APIProposals` and
//!   `WorkbenchModules` arrays of the `Land.VSCodeContributions/1` fact.
//! - `MUST` read the TypeScript candidate list from `Fact::Scan::File::Fn::Fn`,
//!   the same walk the fact scan uses (mechanism: one call).
//! - Refuses a missing API proposal registry or unreadable candidate file with
//!   `Err` naming the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Literal and same-file `const` identifiers only; unresolved computed keys
//!   are omitted rather than guessed.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
	path::Path,
};

use regex::Regex;

use serde_json::{Value, json};

use super::Text as TextScan;

fn Re(Pattern:&str) -> Result<Regex, String> {

	Regex::new(Pattern)
		.map_err(|Why| format!("contribution regex {Pattern}: {Why}"))
}

fn Resolve(
	From:&str,

	Spec:&str,

	Known:&HashMap<String, usize>,
) -> Option<String> {

	if !Spec.starts_with('.') {
		return None;
	}

	let Parent = From.rsplit_once('/').map(|(Dir, _)| Dir).unwrap_or("");

	let mut Segments:Vec<&str> =
		Parent.split('/').filter(|Each| !Each.is_empty()).collect();

	for Part in Spec.split('/') {
		match Part {
			"." | "" => {},

			".." => {
				Segments.pop();
			},

			Other => Segments.push(Other),
		}
	}

	let mut Base = Segments.join("/");

	for Suffix in [".js", ".ts", ".tsx"] {
		if let Some(Stripped) = Base.strip_suffix(Suffix) {
			Base = Stripped.to_string();

			break;
		}
	}

	for Candidate in [
		format!("{Base}.ts"),

		format!("{Base}.tsx"),

		format!("{Base}/index.ts"),

		format!("{Base}/index.tsx"),

		Base,
	] {
		if Known.contains_key(&Candidate) {
			return Some(Candidate);
		}
	}

	None
}

/// Extract the source-declared contribution rows.
pub fn Fn(Editor:&Path) -> Result<Value, String> {

	let Source = Editor.join("src");

	let Candidates = crate::Fact::Scan::File::Fn::Fn(&Source);

	let mut Files:Vec<(String, String)> = Vec::new();

	for (Path, Relative) in Candidates {
		if Relative.ends_with(".d.ts") {
			continue;
		}

		let Text = std::fs::read_to_string(&Path).map_err(|Why| {
			format!("contribution source {}: {Why}", Path.display())
		})?;

		Files.push((Relative, Text));
	}

	let Known:HashMap<String, usize> = Files
		.iter()
		.enumerate()
		.map(|(Index, (Relative, _))| (Relative.clone(), Index))
		.collect();

	let Import = Re(
		r#"(?s)(?:import|export)\s+(?:[^'";]*?\s+from\s+)?['"]([^'"]+)['"]"#,
	)?;

	let Dynamic = Re(r#"import\(\s*['"]([^'"]+)['"]\s*\)"#)?;

	let Entries = [
		("common", "vs/workbench/workbench.common.main.ts"),

		("desktop", "vs/workbench/workbench.desktop.main.ts"),

		("web", "vs/workbench/workbench.web.main.ts"),
	];

	let mut Reach:BTreeMap<String, u8> = BTreeMap::new();

	let mut Importers:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Side, Entry) in Entries {
		if !Known.contains_key(Entry) {
			return Err(format!(
				"contribution workbench entry {} is missing",

				Source.join(Entry).display()
			));
		}

		let Bit = match Side {
			"common" => 1u8,

			"desktop" => 2u8,

			_ => 4u8,
		};

		let mut Seen:BTreeSet<String> = BTreeSet::new();

		let mut Queue:VecDeque<String> = VecDeque::new();

		Queue.push_back(Entry.to_string());

		while let Some(Current) = Queue.pop_front() {
			if !Seen.insert(Current.clone()) {
				continue;
			}

			*Reach.entry(Current.clone()).or_insert(0) |= Bit;

			let Some(Index) = Known.get(&Current) else {
				continue;
			};

			let Text = &Files[*Index].1;

			let mut Targets:BTreeSet<String> = BTreeSet::new();

			for Captures in Import.captures_iter(Text) {
				if let Some(Spec) = Captures.get(1) {
					if let Some(Target) =
						Resolve(&Current, Spec.as_str(), &Known)

					{
						Targets.insert(Target);
					}
				}
			}

			for Captures in Dynamic.captures_iter(Text) {
				if let Some(Spec) = Captures.get(1) {
					if let Some(Target) =
						Resolve(&Current, Spec.as_str(), &Known)

					{
						Targets.insert(Target);
					}
				}
			}

			for Target in Targets {
				Importers
					.entry(Target.clone())
					.or_default()
					.insert(Current.clone());

				if !Seen.contains(&Target) {
					Queue.push_back(Target);
				}
			}
		}
	}

	let mut Modules:Vec<Value> = Vec::new();

	for (Module, Bits) in &Reach {
		let mut Sides:Vec<&str> = Vec::new();

		if Bits & 1 != 0 {
			Sides.push("common");
		}

		if Bits & 2 != 0 {
			Sides.push("desktop");
		}

		if Bits & 4 != 0 {
			Sides.push("web");
		}

		let Imported:Vec<String> = Importers
			.get(Module)
			.map(|Set| Set.iter().cloned().collect())
			.unwrap_or_default();

		Modules.push(json!({
			"ImportedBy": Imported,
			"Module": Module,
			"ReachableIn": Sides,
		}));
	}

	let Properties = Re(r"properties\s*:\s*\{")?;

	let mut Configurations:BTreeMap<(String, String), (String, u64, String)> =
		BTreeMap::new();

	let Context =
		Re(r#"new\s+RawContextKey\s*(?:<[^>]*>)?\s*\(\s*['"]([^'"]+)['"]"#)?;

	let View_Call = Re(r"registerViews\s*\(\s*\[")?;

	let Container_Call = Re(r"registerViewContainer\s*\(\s*\{")?;

	let ID = Re(
		r#"(?m)^\s*id\s*:\s*(?:['"]([^'"]+)['"]|([A-Za-z_$][A-Za-z0-9_$]*))"#,
	)?;

	let mut Contexts:BTreeMap<String, (String, u64)> = BTreeMap::new();

	let mut Views:BTreeMap<String, (String, u64)> = BTreeMap::new();

	let mut Containers:BTreeMap<String, (String, u64)> = BTreeMap::new();

	for (Relative, Text) in &Files {
		let Mutated = Text.as_str();

		let Qualified = Mutated.contains("registerConfiguration(")

			|| Relative.ends_with("ConfigurationSchema.ts")

			|| Mutated.contains("IConfigurationNode");

		if Qualified && Mutated.contains("properties") {
			let Consts = TextScan::Consts(Mutated);

			for Matched in Properties.find_iter(Mutated) {
				let Open = Matched.end() - 1;

				for (Key, Index, Kind) in
					TextScan::Top_Keys(Mutated, Open, &Consts)

				{
					if !Key.contains('.') {
						continue;
					}

					Configurations
						.entry((Relative.clone(), Key.clone()))
						.or_insert((Kind, TextScan::Line(Mutated, Index), Key));
				}
			}
		}

		if Mutated.contains("new RawContextKey") {
			for Captures in Context.captures_iter(Mutated) {
				if let Some(Key) = Captures.get(1) {
					let Start =
						Captures.get(0).map(|Each| Each.start()).unwrap_or(0);

					Contexts.entry(Key.as_str().to_string()).or_insert((
						Relative.clone(),

						TextScan::Line(Mutated, Start),
					));
				}
			}
		}

		if Mutated.contains("registerViewContainer") {
			let Consts = TextScan::Consts(Mutated);

			for Matched in Container_Call.find_iter(Mutated) {
				let End = (Matched.end() + 900).min(Mutated.len());

				let Slice = &Mutated[Matched.start()..End];

				if let Some(Captures) = ID.captures(Slice) {
					let Resolved = Captures
						.get(1)
						.map(|Each| Each.as_str().to_string())
						.or_else(|| {
							Captures.get(2).and_then(|Each| {
								Consts.get(Each.as_str()).cloned()
							})
						});

					if let Some(ID) = Resolved {
						Containers.entry(ID).or_insert((
							Relative.clone(),

							TextScan::Line(Mutated, Matched.start()),
						));
					}
				}
			}
		}

		if Mutated.contains("registerViews") {
			let Consts = TextScan::Consts(Mutated);

			for Matched in View_Call.find_iter(Mutated) {
				let End = (Matched.end() + 600).min(Mutated.len());

				let Slice = &Mutated[Matched.start()..End];

				if let Some(Captures) = ID.captures(Slice) {
					let Resolved = Captures
						.get(1)
						.map(|Each| Each.as_str().to_string())
						.or_else(|| {
							Captures.get(2).and_then(|Each| {
								Consts.get(Each.as_str()).cloned()
							})
						});

					if let Some(ID) = Resolved {
						Views.entry(ID).or_insert((
							Relative.clone(),

							TextScan::Line(Mutated, Matched.start()),
						));
					}
				}
			}
		}
	}

	let mut Configuration_Rows:Vec<Value> = Configurations
		.into_iter()
		.map(|((Module, Key), (Kind, Line, _))| {
			json!({"Key": Key, "Line": Line, "Module": Module, "Type": Kind})
		})
		.collect();

	Configuration_Rows.sort_by(|A, B| {
		let Key = |Each:&Value| {
			format!(
				"{}:{}:{}",

				Each["Module"].as_str().unwrap_or(""),

				Each["Line"].as_u64().unwrap_or(0),

				Each["Key"].as_str().unwrap_or("")
			)
		};

		Key(A).cmp(&Key(B))
	});

	let Proposal_Path = Editor
		.join("src/vs/platform/extensions/common/extensionsApiProposals.ts");

	let Proposal_Text =
		std::fs::read_to_string(&Proposal_Path).map_err(|Why| {
			format!(
				"contribution api proposals {}: {Why}",

				Proposal_Path.display()
			)
		})?;

	let Proposal = Re(
		r#"(?m)^\s*([A-Za-z_][A-Za-z0-9_]*)\s*:\s*\{\s*\n?\s*proposal\s*:\s*['"]([^'"]+)['"]"#,
	)?;

	let mut Proposals:Vec<Value> = Proposal
		.captures_iter(&Proposal_Text)
		.filter_map(|Captures| {
			Some(json!({
				"ID": Captures.get(1)?.as_str(),
				"Proposal": Captures.get(2)?.as_str(),
			}))
		})
		.collect();

	Proposals.sort_by(|A, B| {
		A["ID"].as_str().unwrap_or("").cmp(B["ID"].as_str().unwrap_or(""))
	});

	let Token = Re(r"[A-Za-z_][A-Za-z0-9_.-]*")?;

	let mut Uses:HashMap<String, usize> = HashMap::new();

	for (_, Text) in &Files {
		for Matched in Token.find_iter(Text) {
			let Word = Matched.as_str();

			if Contexts.contains_key(Word) {
				*Uses.entry(Word.to_string()).or_insert(0) += 1;
			} else if let Some((_, Tail)) = Word.rsplit_once('.') {
				if Contexts.contains_key(Tail) {
					*Uses.entry(Tail.to_string()).or_insert(0) += 1;
				}
			}
		}
	}

	let Context_Rows:Vec<Value> = Contexts
		.into_iter()
		.map(|(ID, (Module, Line))| {
			let References = *Uses.get(&ID).unwrap_or(&0);

			json!({"ID": ID, "Line": Line, "Module": Module, "References": References})
		})
		.collect();

	let View_Rows:Vec<Value> = Views
		.into_iter()
		.map(
			|(ID, (Module, Line))| json!({"ID": ID, "Line": Line, "Module": Module}),
		)
		.collect();

	let Container_Rows:Vec<Value> = Containers
		.into_iter()
		.map(
			|(ID, (Module, Line))| json!({"ID": ID, "Line": Line, "Module": Module}),
		)
		.collect();

	Ok(json!({
		"APIProposals": Proposals,
		"ConfigurationKeys": Configuration_Rows,
		"ContextKeys": Context_Rows,
		"ViewContainers": Container_Rows,
		"Views": View_Rows,
		"WorkbenchModules": Modules,
	}))
}
