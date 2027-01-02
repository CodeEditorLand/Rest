//! # Fact::Upstream::Contribution::Source: source-declared contribution rows
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Value, String>`: returns the `ConfigurationKeys`,
//!   `Views`, `ViewContainers`, `ContextKeys`, `APIProposals` and
//!   `WorkbenchModules` arrays of the `Land.VSCodeContributions/1` fact;
//!   `ConfigurationKeys` rows carry the resolved upstream `Symbol` expression
//!   when the key was computed from one.
//! - `MUST` read the TypeScript candidate list from `Fact::Scan::File::Fn::Fn`,
//!   the same walk the fact scan uses (mechanism: one call).
//! - Workbench import adjacency (static imports/re-exports and dynamic
//!   `import('...')`), API proposal entries and `new RawContextKey(...)` context
//!   keys come from the shared OXC parse/traversal (`Syntactic::TypeScript`); a
//!   candidate file with parse diagnostics contributes no rows and a proposal
//!   parse failure is refused with its path.
//! - Refuses a missing API proposal registry or unreadable candidate file with
//!   `Err` naming the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Literal, same-file and imported `const`/`enum`/`namespace`/`object`
//!   identifiers (including relative re-exports, `export *` and spread property
//!   maps) resolve through `Symbols`; unresolved computed keys are omitted
//!   rather than guessed.
//! - The `properties`/view/container extraction and `Symbols` resolution still
//!   use the retained source-text scanners; context-key `References` stay a raw
//!   token count, not an AST identifier-reference count.

use std::{collections::VecDeque, path::Path};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};

use super::Text as TextScan;

fn Re(Pattern: &str) -> Result<std::sync::Arc<regex::Regex>, String> {
	Hosted::Regex::Cache::Fn(Pattern)
		.map_err(|Why| format!("contribution regex {Pattern}: {Why}"))
}

pub(super) fn Resolve(
	From: &str,

	Spec: &str,

	Known: &BBTreeMap<String, usize>,
) -> Option<String> {
	if !Spec.starts_with('.') {
		return None;
	}

	let Parent = From.rsplit_once('/').map(|(Dir, _)| Dir).unwrap_or("");

	let mut Segments: Vec<&str> =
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
pub fn Fn(Editor: &Path) -> Result<Value, String> {
	let Source = Editor.join("src");

	let Candidates: Vec<(std::path::PathBuf, String)> =
		crate::Fact::Scan::File::Fn::Fn(&Source)
			.into_iter()
			.filter(|(_, Relative)| !Relative.ends_with(".d.ts"))
			.collect();

	// Candidate files are independent reads; read them concurrently on the
	// shared Hosted Rayon pool and fold in candidate order so the first read
	// failure and the file order match a sequential pass.
	let Read_Results: Vec<Result<(String, String), String>> =
		super::Parallel_Map(&Candidates, |(Path, Relative)| {
			Hosted::Scan::File::Text(Path)
				.map(|Text| (Relative.clone(), Text.to_string()))
				.map_err(|Why| {
					format!("contribution source {}: {Why}", Path.display())
				})
		});

	let mut Files: Vec<(String, String)> =
		Vec::with_capacity(Read_Results.len());

	for Each in Read_Results {
		Files.push(Each?);
	}

	let Known: BBTreeMap<String, usize> = Files
		.iter()
		.enumerate()
		.map(|(Index, (Relative, _))| (Relative.clone(), Index))
		.collect();

	// Each module's resolved static and dynamic relative imports are
	// independent; parse each file once through the shared OXC boundary and
	// precompute the sorted target sets concurrently so the breadth-first
	// reachability walk below only traverses them.
	let Adjacency: Vec<Vec<String>> =
		super::Parallel_Map(&Files, |(Relative, Text)| {
			let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

			let Parsed = Syntactic::TypeScript::Parse::File::Fn(
				&Allocator,
				Text,
				Relative,
			);

			let mut Targets: BBTreeSet<String> = BBTreeSet::new();

			if Parsed.diagnostics.is_empty() {
				let mut Collector = Specifier_Collector::default();

				Syntactic::TypeScript::Traverse::Fn(
					&Parsed.program,
					&mut Collector,
				);

				for Spec in Collector
					.Static
					.iter()
					.chain(Collector.Dynamic.iter())
				{
					if let Some(Target) =
						Resolve(Relative, Spec, &Known)
					{
						Targets.insert(Target);
					}
				}
			}

			Targets.into_iter().collect()
		});

	let mut Reach: BBTreeMap<String, u8> = BBTreeMap::new();

	let mut Importers: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for (Side, Entry) in [
		("common", "vs/workbench/workbench.common.main.ts"),
		("desktop", "vs/workbench/workbench.desktop.main.ts"),
		("web", "vs/workbench/workbench.web.main.ts"),
	] {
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

		let mut Seen: BBTreeSet<String> = BBTreeSet::new();

		let mut Queue: VecDeque<String> = VecDeque::new();

		Queue.push_back(Entry.to_string());

		while let Some(Current) = Queue.pop_front() {
			if !Seen.insert(Current.clone()) {
				continue;
			}

			*Reach.entry(Current.clone()).or_insert(0) |= Bit;

			let Some(Index) = Known.get(&Current) else {
				continue;
			};

			for Target in &Adjacency[*Index] {
				Importers
					.entry(Target.clone())
					.or_default()
					.insert(Current.clone());

				if !Seen.contains(Target) {
					Queue.push_back(Target.clone());
				}
			}
		}
	}

	let mut Modules: Vec<Value> = Vec::new();

	for (Module, Bits) in &Reach {
		let mut Sides: Vec<&str> = Vec::new();

		if Bits & 1 != 0 {
			Sides.push("common");
		}

		if Bits & 2 != 0 {
			Sides.push("desktop");
		}

		if Bits & 4 != 0 {
			Sides.push("web");
		}

		let Imported: Vec<String> = Importers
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

	let Properties_Ref =
		Re(r"properties\s*:\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*[,}]")?;


	let View_Call = Re(r"registerViews\s*\(\s*\[")?;

	let Container_Call = Re(r"registerViewContainer\s*\(\s*\{")?;

	let ID = Re(
		r#"(?m)^\s*id\s*:\s*(?:['"]([^'"]+)['"]|([A-Za-z_$][A-Za-z0-9_$]*))"#,
	)?;

	let Symbols = super::Symbols::Build(&Files, &Known);

	// Each file's declared configuration keys, context keys, containers and
	// views are independent; extract the files concurrently on the shared
	// Hosted Rayon pool and fold in file order with first-wins inserts below.
	let Extracted_Files: Vec<Extracted> =
		super::Parallel_Map(&Files, |(Relative, Text)| {
			Extract(
				Relative,
				Text,
				&Properties,
				&Properties_Ref,
				&View_Call,
				&Container_Call,
				&ID,
				&Symbols,
			)
		});

	let mut Configurations: BBTreeMap<(String, String), (String, u64, String)> =
		BBTreeMap::new();

	let mut Contexts: BBTreeMap<String, (String, u64)> = BBTreeMap::new();

	let mut Views: BBTreeMap<String, (String, u64)> = BBTreeMap::new();

	let mut Containers: BBTreeMap<String, (String, u64)> = BBTreeMap::new();

	for Local in Extracted_Files {
		for (Key, Value) in Local.Configurations {
			Configurations.entry(Key).or_insert(Value);
		}

		for (Key, Value) in Local.Contexts {
			Contexts.entry(Key).or_insert(Value);
		}

		for (Key, Value) in Local.Containers {
			Containers.entry(Key).or_insert(Value);
		}

		for (Key, Value) in Local.Views {
			Views.entry(Key).or_insert(Value);
		}
	}

	let mut Configuration_Rows: Vec<Value> = Configurations
		.into_iter()
		.map(|((Module, Key), (Kind, Line, Symbol))| {
			json!({
				"Key": Key,
				"Line": Line,
				"Module": Module,
				"Symbol": Symbol,
				"Type": Kind
			})
		})
		.collect();

	Configuration_Rows.sort_by(|A, B| {
		let Key = |Each: &Value| {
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
		Hosted::Scan::File::Text(&Proposal_Path).map_err(|Why| {
			format!(
				"contribution api proposals {}: {Why}",
				Proposal_Path.display()
			)
		})?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		&Proposal_Text,
		"extensionsApiProposals.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"contribution api proposals {}: TypeScript parse error: {}",
			Proposal_Path.display(),
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Collector = Proposal_Collector::default();

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	let mut Proposals: Vec<Value> = Collector
		.Out
		.into_iter()
		.map(|(ID, Proposal)| json!({"ID": ID, "Proposal": Proposal}))
		.collect();

	Proposals.sort_by(|A, B| {
		A["ID"].as_str().unwrap_or("").cmp(B["ID"].as_str().unwrap_or(""))
	});

	let Token = Re(r"[A-Za-z_][A-Za-z0-9_.-]*")?;

	// Context-key reference counts are additive across files; count each file
	// concurrently on the shared Hosted Rayon pool and sum in file order.
	let Uses_By_File: Vec<BBTreeMap<String, usize>> =
		super::Parallel_Map(&Files, |(_, Text)| {
			let mut Local: BBTreeMap<String, usize> = BBTreeMap::new();

			for Matched in Token.find_iter(Text) {
				let Word = Matched.as_str();

				if Contexts.contains_key(Word) {
					*Local.entry(Word.to_string()).or_insert(0) += 1;
				} else if let Some((_, Tail)) = Word.rsplit_once('.') {
					if Contexts.contains_key(Tail) {
						*Local.entry(Tail.to_string()).or_insert(0) += 1;
					}
				}
			}

			Local
		});

	let mut Uses: BBTreeMap<String, usize> = BBTreeMap::new();

	for Local in Uses_By_File {
		for (Word, Count) in Local {
			*Uses.entry(Word).or_insert(0) += Count;
		}
	}

	let Context_Rows: Vec<Value> = Contexts
		.into_iter()
		.map(|(ID, (Module, Line))| {
			let References = *Uses.get(&ID).unwrap_or(&0);

			json!({"ID": ID, "Line": Line, "Module": Module, "References": References})
		})
		.collect();

	let View_Rows: Vec<Value> = Views
		.into_iter()
		.map(
			|(ID, (Module, Line))| json!({"ID": ID, "Line": Line, "Module": Module}),
		)
		.collect();

	let Container_Rows: Vec<Value> = Containers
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

/// Per-file source-declared contribution extraction.
#[derive(Default)]
struct Extracted {
	Configurations: BBTreeMap<(String, String), (String, u64, String)>,

	Contexts: BBTreeMap<String, (String, u64)>,

	Containers: BBTreeMap<String, (String, u64)>,

	Views: BBTreeMap<String, (String, u64)>,
}

/// Extract one source file's configuration keys, context keys, containers and
/// views from its text.
fn Extract(
	Relative: &str,

	Text: &str,

	Properties: &regex::Regex,

	Properties_Ref: &regex::Regex,

	View_Call: &regex::Regex,

	Container_Call: &regex::Regex,

	ID: &regex::Regex,

	Symbols: &super::Symbols::Index,
) -> Extracted {
	let mut Local = Extracted::default();

	let Mutated = Text;

	let Qualified = Mutated.contains("registerConfiguration(")
		|| Relative.ends_with("ConfigurationSchema.ts")
		|| Mutated.contains("IConfigurationNode");

	if Qualified && Mutated.contains("properties") {
		for Matched in Properties.find_iter(Mutated) {
			let Open = Matched.end() - 1;

			for Entry in super::Symbols::Extract_Properties(
				Symbols, Relative, Mutated, Open,
			) {
				if !Entry.Key.contains('.') {
					continue;
				}

				Local
					.Configurations
					.entry((Relative.to_string(), Entry.Key.clone()))
					.or_insert((
						Entry.Type,
						TextScan::Line(Mutated, Entry.Index),
						Entry.Symbol,
					));
			}
		}

		for Captures in Properties_Ref.captures_iter(Mutated) {
			let Some(Expr) = Captures.get(1) else {
				continue;
			};

			let Start = Captures.get(0).map(|Each| Each.start()).unwrap_or(0);

			for Entry in super::Symbols::Extract_Properties_Reference(
				Symbols,
				Relative,
				Expr.as_str(),
				Start,
			) {
				if !Entry.Key.contains('.') {
					continue;
				}

				Local
					.Configurations
					.entry((Relative.to_string(), Entry.Key.clone()))
					.or_insert((
						Entry.Type,
						TextScan::Line(Mutated, Entry.Index),
						Entry.Symbol,
					));
			}
		}
	}

	if Mutated.contains("new RawContextKey") {
		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::File::Fn(
			&Allocator,
			Mutated,
			Relative,
		);

		if Parsed.diagnostics.is_empty() {
			let mut Collector = Context_Collector::default();

			Syntactic::TypeScript::Traverse::Fn(
				&Parsed.program,
				&mut Collector,
			);

			for (Key, Start) in Collector.Out {
				Local.Contexts.entry(Key).or_insert((
					Relative.to_string(),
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
				if let Some(ID) = Captures
					.get(1)
					.map(|Each| Each.as_str().to_string())
					.or_else(|| {
						Captures
							.get(2)
							.and_then(|Each| Consts.get(Each.as_str()).cloned())
					}) {
					Local.Containers.entry(ID).or_insert((
						Relative.to_string(),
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
				if let Some(ID) = Captures
					.get(1)
					.map(|Each| Each.as_str().to_string())
					.or_else(|| {
						Captures
							.get(2)
							.and_then(|Each| Consts.get(Each.as_str()).cloned())
					}) {
					Local.Views.entry(ID).or_insert((
						Relative.to_string(),
						TextScan::Line(Mutated, Matched.start()),
					));
				}
			}
		}
	}

	Local
}

#[cfg(test)]
mod Test {
	use super::Fn;

	fn Scratch(Name: &str) -> std::path::PathBuf {
		let Editor = std::env::temp_dir().join(format!(
			"land-contribution-source-{Name}-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Editor);

		let Workbench = Editor.join("src/vs/workbench");

		let Platform = Editor.join("src/vs/platform/extensions/common");

		std::fs::create_dir_all(&Workbench).expect("create workbench dir");

		std::fs::create_dir_all(&Platform).expect("create platform dir");

		let Chat_Common = Editor.join("src/vs/platform/chat/common");

		let Chat_Workbench_Common =
			Editor.join("src/vs/workbench/contrib/chat/common");

		let Chat_Browser = Editor.join("src/vs/workbench/contrib/chat/browser");

		std::fs::create_dir_all(&Chat_Common).expect("create chat common dir");

		std::fs::create_dir_all(&Chat_Workbench_Common)
			.expect("create chat workbench common dir");

		std::fs::create_dir_all(&Chat_Browser)
			.expect("create chat browser dir");

		for Entry in [
			"workbench.common.main.ts",
			"workbench.desktop.main.ts",
			"workbench.web.main.ts",
		] {
			std::fs::write(Workbench.join(Entry), "export {};\n")
				.expect("write workbench entry");
		}

		std::fs::write(
			Workbench.join("alpha.ts"),
			"const K = new RawContextKey('alpha.key', true);\n",
		)
		.expect("write alpha");

		std::fs::write(
			Workbench.join("beta.ts"),

			"const K = new RawContextKey('alpha.key', false);\nconst B = new RawContextKey('beta.key', true);\n",
		)
		.expect("write beta");

		std::fs::write(
			Workbench.join("types.d.ts"),
			"declare const K = new RawContextKey('ignored.key', true);\n",
		)
		.expect("write declarations");

		std::fs::write(
			Platform.join("extensionsApiProposals.ts"),
			"export const proposals = {};\n",
		)
		.expect("write proposals");

		std::fs::write(
			Chat_Common.join("chatSettings.ts"),
			"export const ChatAIDisabledSettingId = 'chat.disableAIFeatures';\n",
		)
		.expect("write chat settings");

		std::fs::write(
			Chat_Workbench_Common.join("constants.ts"),

			"export { ChatAIDisabledSettingId } from '../../../../platform/chat/common/chatSettings.js';\n",
		)
		.expect("write chat constants");

		std::fs::write(
			Chat_Browser.join("chat.shared.contribution.ts"),

			"import { ChatAIDisabledSettingId } from '../common/constants.js';\nregisterConfiguration({ properties: { [ChatAIDisabledSettingId]: { type: 'boolean' } } });\n",
		)
		.expect("write chat contribution");

		Editor
	}

	#[test]
	fn parallel_source_scan_keeps_first_wins_and_counts() {
		let Editor = Scratch("parallel");

		let Sequential = Fn(&Editor).expect("sequential source scan");

		let Again = Fn(&Editor).expect("repeated source scan");

		assert_eq!(Sequential, Again, "repeated scans produce the same fact");

		let Contexts =
			Sequential["ContextKeys"].as_array().expect("context key rows");

		assert_eq!(
			Contexts.len(),
			2,
			"declarations file is skipped: {Contexts:?}"
		);

		let Alpha = Contexts
			.iter()
			.find(|Each| Each["ID"] == "alpha.key")
			.expect("alpha.key row");

		assert_eq!(
			Alpha["Module"], "vs/workbench/alpha.ts",
			"first file in walk order wins a duplicate key"
		);

		assert_eq!(
			Alpha["References"].as_u64(),
			Some(2),
			"both declaration tokens count as references"
		);

		let Beta = Contexts
			.iter()
			.find(|Each| Each["ID"] == "beta.key")
			.expect("beta.key row");

		assert_eq!(Beta["References"].as_u64(), Some(1));

		assert!(
			!Contexts.iter().any(|Each| Each["ID"] == "ignored.key"),
			"declaration files are excluded"
		);

		let Configurations = Sequential["ConfigurationKeys"]
			.as_array()
			.expect("configuration key rows");

		let Chat = Configurations
			.iter()
			.find(|Each| Each["Key"] == "chat.disableAIFeatures")
			.expect("imported chat setting key");

		assert_eq!(Chat["Symbol"], "ChatAIDisabledSettingId");

		let Concurrent: Vec<_> = std::thread::scope(|Scope| {
			let Handles: Vec<_> =
				(0..4).map(|_| Scope.spawn(|| Fn(&Editor))).collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("source worker"))
				.collect()
		});

		for Each in Concurrent {
			assert_eq!(
				Each.expect("concurrent source scan"),
				Sequential,
				"concurrent source scan equals the sequential pass"
			);
		}

		let _ = std::fs::remove_dir_all(&Editor);
	}
}

#[derive(Default)]
struct Specifier_Collector {
	Static: Vec<String>,

	Dynamic: Vec<String>,
}

impl<'a> Visit<'a> for Specifier_Collector {
	fn visit_import_declaration(&mut self, It: &ImportDeclaration<'a>) {
		if let Some(Each) = It.source.value.as_str() {
			self.Static.push(Each.to_string());
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_from_declaration(
		&mut self,

		It: &ExportFromDeclaration<'a>,
	) {
		if let Some(Each) = It.source.value.as_str() {
			self.Static.push(Each.to_string());
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It: &ExportAllDeclaration<'a>) {
		if let Some(Each) = It.source.value.as_str() {
			self.Static.push(Each.to_string());
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_import_expression(&mut self, It: &ImportExpression<'a>) {
		if let Expression::StringLiteral(Each) = &It.source {
			if let Some(Spec) = Each.value.as_str() {
				self.Dynamic.push(Spec.to_string());
			}
		}

		walk::walk_import_expression(self, It);
	}
}

#[derive(Default)]
struct Proposal_Collector {
	Out: Vec<(String, String)>,
}

impl<'a> Visit<'a> for Proposal_Collector {
	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		if let PropertyKey::StaticIdentifier(Key) = &It.key {
			if let Expression::ObjectExpression(Object) = &It.value {
				for Kind in &Object.properties {
					if let ObjectPropertyKind::ObjectProperty(Property) = Kind {
						if let (
							PropertyKey::StaticIdentifier(Name),
							Expression::StringLiteral(Lit),
						) = (&Property.key, &Property.value)
						{
							if Name.name.as_str() == "proposal" {
								if let Some(Value) = Lit.value.as_str() {
									self.Out.push((
										Key.name.as_str().to_string(),
										Value.to_string(),
									));
								}

								break;
							}
						}
					}
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

#[derive(Default)]
struct Context_Collector {
	Out: Vec<(String, usize)>,
}

impl<'a> Visit<'a> for Context_Collector {
	fn visit_new_expression(&mut self, It: &NewExpression<'a>) {
		if let Expression::Identifier(Ident) = &It.callee {
			if Ident.name.as_str() == "RawContextKey" {
				if let Some(Argument::StringLiteral(Lit)) =
					It.arguments.first()
				{
					if let Some(Key) = Lit.value.as_str() {
						self
							.Out
							.push((Key.to_string(), It.span.start as usize));
					}
				}
			}
		}

		walk::walk_new_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		ExportAllDeclaration,
		ExportFromDeclaration,
		Expression,
		ImportDeclaration,
		ImportExpression,
		NewExpression,
		ObjectProperty,
		ObjectPropertyKind,
		PropertyKey,
	},
	Traverse::{Visit, walk},
};
