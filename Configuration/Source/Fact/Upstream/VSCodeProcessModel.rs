//! # Fact::Upstream::VSCodeProcessModel: publish upstream VS Code + Land runtime process-model facts
//!
//! ## Contract
//! - `Inputs(Root) -> Vec<(String, PathBuf)>`: the exact source files the
//!   derivation reads, keyed `upstream=<editor-relative path>` or
//!   `land=<land-relative path>`:
//!   - upstream process-host modules: every
//!     `src/vs/platform/*/electron-main/*.ts` module, the hosts that declare
//!     and start child processes,
//!   - upstream bootstrap modules: top-level `src/*.ts` modules and the
//!     renderer `src/vs/workbench/*.main.ts` modules,
//!   - Land runtime descriptor sources: the ProcessManagement, server service,
//!     source-control Git, daemon, plugin sandbox and updater directories plus
//!     the upstream identity probe file.
//! - `Fn(Root) -> Result<Vec<Store::Upstream::VSCodeProcessModel::Type>,
//!   String>`: derives typed rows from those scanned sources, never from a hand
//!   process table:
//!   - upstream: every `entryPoint: 'vs/...'` literal in a host module derives
//!     one row for the declared entry module when its upstream `.ts` source
//!     exists; every `./vs/...` import in a top-level bootstrap module derives
//!     that entry; every renderer `*.main.ts` module derives a renderer row.
//!     The entry is kept relative to the upstream root, so any configured
//!     upstream version or profile works, and `LAND_VSCODE_SOURCE` remaps the
//!     scanned root through `Fact::Upstream::Identity::Resolve_Path`;
//!   - Land runtime: every `ChildSpecification::New("<name>"` derives a
//!     supervised child node and every
//!     `Process::Specification::Specification::New("<program>"` derives an external or
//!     runtime-probe node, with role, owner and host derived from the scanned
//!     path and program name. Runtime control stays with
//!     `Hosted::Platform::Process`/`Supervisor`; the rows describe the call
//!     sites as process graph nodes.
//! - `Publish(Store_Path, Root) -> Result<usize, String>`: `Fn` then
//!   `Store::Upstream::VSCodeProcessModel::Write`.
//! - `Input_Digest(Root) -> String`: semantic digest over `Inputs` used by
//!   `CLI::Run::Inspect::Fact::SidePassCache::Kind::VSCodeProcessModel`.
//! - `MUST` derive every row from scanned content; a missing upstream entry
//!   source is skipped rather than guessed, and a missing input makes the
//!   digest change (no stale cached rows).
//! - `MUST NOT` depend on the running binary, a build profile or a version
//!   constant.
//!
//! ## Limits
//! - Upstream TypeScript host/entry modules are parsed through the shared OXC
//!   boundary (`Syntactic::TypeScript`); a file with parse diagnostics
//!   contributes no upstream row. Land Rust source text is still scanned for
//!   the shared descriptor constructors; a descriptor whose name is a variable
//!   (not a string literal) is not a row.
//! - Rows are deduplicated by process name in input order, so the first scanned
//!   call site names the process instance and provenance.
//! - The upstream host scan reads only the platform `electron-main` process
//!   hosts and the top-level bootstrap imports; renderer worker and webview
//!   modules are not declared through `entryPoint` literals.

/// Land source directories scanned for runtime process descriptors.
pub const Land_Source_Roots: &[&str] = &[
	"Element/Mountain/Configuration/Source/ProcessManagement",
	"Element/Mountain/Configuration/Source/Binary/Service",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git",
	"Element/Mountain/Configuration/Source/Environment/Core/Utility",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process",
	"Element/Air/Configuration/Source/Binary/Support/Daemon",
	"Element/Air/Configuration/Source/Daemon",
	"Element/Air/Configuration/Source/Plugins/Runtime",
	"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2",
	"Element/Vine/Configuration/Source/Host",
	"Element/Grove/Configuration/Source/Host",
];

/// Land source files scanned for external runtime process definitions.
pub const Land_Source_Files: &[&str] =
	&["Element/Rest/Configuration/Source/Fact/Upstream/Identity.rs"];

/// Returns the exact source files the derivation reads, keyed upstream or land.
pub fn Inputs(Root: &Path) -> Vec<(String, PathBuf)> {
	let Editor = crate::Fact::Upstream::Identity::Resolve_Path(Root);

	let mut Out: Vec<(String, PathBuf)> = Vec::new();

	for Path in Platform_Host_Files(&Editor) {
		if let Some(Relative) = Relative_To(&Editor, &Path) {
			Out.push((format!("upstream={Relative}"), Path));
		}
	}

	for Path in Bootstrap_Files(&Editor) {
		if let Some(Relative) = Relative_To(&Editor, &Path) {
			Out.push((format!("upstream={Relative}"), Path));
		}
	}

	for Relative in Land_Source_Roots {
		let Directory = Root.join(Relative);

		for Path in Hosted::Scan::Files::Fn(
			&Directory,
			&Hosted::Scan::Options::ScanOptionsRow {
				Extensions: &["rs"],

				..Hosted::Scan::Options::ScanOptionsRow::default()
			},
		) {
			if let Some(Land_Relative) = Relative_To(Root, &Path) {
				Out.push((format!("land={Land_Relative}"), Path));
			}
		}
	}

	for Relative in Land_Source_Files {
		let Path = Root.join(Relative);

		if Path.is_file() {
			Out.push((format!("land={Relative}"), Path));
		}
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Out
}

/// Derives VSCodeProcessModel rows from the scanned upstream and runtime
/// sources.
pub fn Fn(
	Root: &Path,
) -> Result<Vec<Store::Upstream::VSCodeProcessModel::Type>, String> {
	let Editor = crate::Fact::Upstream::Identity::Resolve_Path(Root);

	let mut Rows: Vec<Store::Upstream::VSCodeProcessModel::Type> = Vec::new();

	let mut Seen: std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for (Key, Path) in Inputs(Root) {
		let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
			continue;
		};

		if let Some(Relative) = Key.strip_prefix("upstream=") {
			Upstream_Rows(&Editor, Relative, &Text, &mut Rows, &mut Seen)?;
		} else if let Some(Relative) = Key.strip_prefix("land=") {
			Runtime_Rows(Relative, &Text, &mut Rows, &mut Seen)?;
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Process
			.cmp(&Right.Process)
			.then(Left.Role.cmp(&Right.Role))
			.then(Left.Entry.cmp(&Right.Entry))
	});

	for (Index, Row) in Rows.iter_mut().enumerate() {
		Row.Index = Index as u32;
	}

	Ok(Rows)
}

/// Semantic digest of the exact upstream and runtime inputs the derivation
/// reads.
pub fn Input_Digest(Root: &Path) -> String {
	let Inputs = Inputs(Root);

	let mut Parts: Vec<String> = Vec::with_capacity(Inputs.len());

	for (Key, Path) in Inputs {
		match Hosted::Digest::Tree::File(&Path) {
			Ok((Digest, Bytes)) => {
				Parts.push(format!("{Key}:{Digest}:{Bytes}"))
			},

			Err(_) => Parts.push(format!("{Key}:missing")),
		}
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Digest::Parts::Fn(&Refs)
}

/// Derives and publishes VSCodeProcessModel rows from the scanned sources.
pub fn Publish(Store_Path: &Path, Root: &Path) -> Result<usize, String> {
	let Rows = Fn(Root)?;

	Store::Upstream::VSCodeProcessModel::Write(Store_Path, &Rows)?;

	Ok(Rows.len())
}

fn Platform_Host_Files(Editor: &Path) -> Vec<PathBuf> {
	let Platform = Editor.join("src/vs/platform");

	let Ok(Entries) = std::fs::read_dir(&Platform) else {
		return Vec::new();
	};

	let mut Hosts: Vec<PathBuf> = Entries
		.flatten()
		.map(|Entry| Entry.path().join("electron-main"))
		.filter(|Directory| Directory.is_dir())
		.collect();

	Hosts.sort();

	let mut Out: Vec<PathBuf> = Vec::new();

	for Directory in Hosts {
		Out.extend(Flat_TypeScript(&Directory));
	}

	Out
}

fn Bootstrap_Files(Editor: &Path) -> Vec<PathBuf> {
	let mut Out: Vec<PathBuf> = Flat_TypeScript(&Editor.join("src"));

	let Workbench = Editor.join("src/vs/workbench");

	let Ok(Entries) = std::fs::read_dir(&Workbench) else {
		return Out;
	};

	let mut Renderers: Vec<PathBuf> = Entries
		.flatten()
		.map(|Entry| Entry.path())
		.filter(|Path| {
			Path.is_file()
				&& Path
					.file_name()
					.and_then(|Each| Each.to_str())
					.map(|Name| Name.ends_with(".main.ts"))
					.unwrap_or(false)
		})
		.collect();

	Renderers.sort();

	Out.extend(Renderers);

	Out.sort();

	Out
}

fn Flat_TypeScript(Directory: &Path) -> Vec<PathBuf> {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return Vec::new();
	};

	let mut Paths: Vec<PathBuf> = Entries
		.flatten()
		.map(|Entry| Entry.path())
		.filter(|Path| {
			Path.is_file()
				&& Path.extension().and_then(|Each| Each.to_str()) == Some("ts")
				&& !Path
					.file_name()
					.and_then(|Each| Each.to_str())
					.map(|Name| Name.ends_with(".d.ts"))
					.unwrap_or(true)
		})
		.collect();

	Paths.sort();

	Paths
}

fn Upstream_Rows(
	Editor: &Path,

	Relative: &str,

	Text: &str,

	Rows: &mut Vec<Store::Upstream::VSCodeProcessModel::Type>,

	Seen: &mut std::collections::BTreeSet<String>,
) -> Result<(), String> {
	if Relative.starts_with("src/vs/platform/")
		&& Relative.contains("/electron-main/")
	{
		for Module in Entry_Points(Text) {
			Push_Module_Row(
				Editor,
				&Module,
				Relative,
				"upstream-entrypoint",
				Rows,
				Seen,
			);
		}

		return Ok(());
	}

	if let Some(Rest) = Relative.strip_prefix("src/vs/workbench/") {
		if !Rest.contains('/') && Rest.ends_with(".main.ts") {
			let Module = Relative.trim_end_matches(".ts");

			let Process = Process_Name(Module);

			Push_Row(
				"renderer",
				"Renderer",
				&Process,
				"StockTS",
				"Upstream",
				Relative,
				&format!("upstream-renderer:{Relative}"),
				Rows,
				Seen,
			);
		}

		return Ok(());
	}

	if Relative.starts_with("src/") && !Relative.starts_with("src/vs/") {
		for Module in Bootstrap_Imports(Text) {
			Push_Module_Row(
				Editor,
				&Module,
				Relative,
				"upstream-import",
				Rows,
				Seen,
			);
		}
	}

	Ok(())
}

fn Push_Module_Row(
	Editor: &Path,

	Module: &str,

	Declared_By: &str,

	Label: &str,

	Rows: &mut Vec<Store::Upstream::VSCodeProcessModel::Type>,

	Seen: &mut std::collections::BTreeSet<String>,
) {
	let Entry = format!("src/{Module}.ts");

	if !Editor.join(&Entry).is_file() {
		return;
	}

	let Role = Role_Of(Module);

	let Process = Process_Name(Module);

	Push_Row(
		Role,
		Kind_Of_Role(Role),
		&Process,
		"StockTS",
		"Upstream",
		&Entry,
		&format!("{Label}:{Module}@{Declared_By}"),
		Rows,
		Seen,
	);
}

fn Runtime_Rows(
	Relative: &str,

	Text: &str,

	Rows: &mut Vec<Store::Upstream::VSCodeProcessModel::Type>,

	Seen: &mut std::collections::BTreeSet<String>,
) -> Result<(), String> {
	let Host = Host_Of(Relative);

	for Name in Matches(Text, r#"ChildSpecification::New\s*\(\s*"([^"]+)""#)? {
		let Role = Child_Role(&Name);

		let Process = Pascal(&Name);

		Push_Row(
			Role,
			Kind_Of_Role(Role),
			&Process,
			"Rust",
			&Host,
			Relative,
			&format!("runtime-child-specification:{Name}@{Relative}"),
			Rows,
			Seen,
		);
	}

	for Name in
		Matches(Text, r#"Process::Specification::Specification::New\s*\(\s*"([^"]+)""#)?
	{
		let External = Is_External_Program(&Name);

		let Role = match External {
			true => "external",

			false => "utility",
		};

		let Owner = match External {
			true => "External",

			false => "Rust",
		};

		let Process = Pascal(&Name);

		Push_Row(
			Role,
			Kind_Of_Role(Role),
			&Process,
			Owner,
			&Host,
			Relative,
			&format!("runtime-process-definition:{Name}@{Relative}"),
			Rows,
			Seen,
		);
	}

	Ok(())
}

#[allow(clippy::too_many_arguments)]
fn Push_Row(
	Role: &str,

	Kind: &str,

	Process: &str,

	Owner: &str,

	Host: &str,

	Entry: &str,

	Source: &str,

	Rows: &mut Vec<Store::Upstream::VSCodeProcessModel::Type>,

	Seen: &mut std::collections::BTreeSet<String>,
) {
	if Process.is_empty() || !Seen.insert(Process.to_string()) {
		return;
	}

	Rows.push(Store::Upstream::VSCodeProcessModel::Type {
		Index: 0,

		Role: Role.to_string(),

		Process: Process.to_string(),

		Kind: Kind.to_string(),

		Owner: Owner.to_string(),

		Host: Host.to_string(),

		Entry: Entry.to_string(),

		Source: Source.to_string(),
	});
}

fn Entry_Points(Text: &str) -> Vec<String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"entry-point.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Vec::new();
	}

	let mut Collector = Entry_Point_Collector::default();

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector
		.Out
		.into_iter()
		.filter(|Module| Module.starts_with("vs/"))
		.collect()
}

fn Bootstrap_Imports(Text: &str) -> Vec<String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"bootstrap.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Vec::new();
	}

	let mut Collector = Bootstrap_Import_Collector::default();

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector
		.Out
		.into_iter()
		.map(|Module| {
			format!(
				"vs/{}",
				Module.trim_end_matches(".js").trim_end_matches(".ts")
			)
		})
		.collect()
}

fn Matches(Text: &str, Pattern: &str) -> Result<Vec<String>, String> {
	let Compiled = Hosted::Regex::Cache::Fn(Pattern)
		.map_err(|Why| format!("process model regex {Pattern}: {Why}"))?;

	Ok(Compiled
		.captures_iter(Text)
		.filter_map(|Capture| {
			Capture.get(1).map(|Matched| Matched.as_str().to_string())
		})
		.collect())
}

fn Role_Of(Module: &str) -> &'static str {
	let Lower = Module.to_lowercase();

	if Lower.contains("extensionhostworker")
		|| Lower.contains("worker/extensionhost")
	{
		"extension-host-worker"
	} else if Lower.contains("extensionhost") {
		"extension-host"
	} else if Lower.contains("sharedprocess") {
		"shared"
	} else if Lower.contains("ptyhost") || Lower.contains("terminal/") {
		"utility"
	} else if Lower.contains("agenthost") {
		"utility"
	} else if Lower.contains("webview") {
		"webview"
	} else if Lower.contains("server") {
		"shared"
	} else if Lower.contains("workbench") {
		"renderer"
	} else if Lower.contains("electron-main") {
		"main"
	} else {
		"utility"
	}
}

fn Kind_Of_Role(Role: &str) -> &'static str {
	match Role {
		"main" => "Main",

		"renderer" => "Renderer",

		"extension-host" | "extension-host-worker" => "ExtensionHost",

		"shared" => "Shared",

		"utility" => "Utility",

		"webview" => "Webview",

		"external" => "External",

		"daemon" => "Daemon",

		_ => "Utility",
	}
}

fn Child_Role(Name: &str) -> &'static str {
	let Lower = Name.to_lowercase();

	if Lower.contains("cocoon") || Lower.contains("ext") {
		"extension-host"
	} else if Lower.contains("server") {
		"shared"
	} else {
		"daemon"
	}
}

fn Is_External_Program(Program: &str) -> bool {
	matches!(
		Program,
		"git" | "node" | "pnpm" | "cargo" | "lsp" | "dap" | "code"
	)
}

fn Process_Name(Module: &str) -> String {
	let Leaf = Module.rsplit('/').next().unwrap_or(Module);

	let Stem = Leaf.split('.').next().unwrap_or(Leaf);

	let Base = match Stem {
		"main" | "index" => {
			let Parent = Module.rsplit('/').nth(1).unwrap_or(Stem);

			match Parent {
				"electron-main" => "main",

				Other => Other,
			}
		},

		Other => Other,
	};

	let Trimmed = Base
		.strip_suffix("Main")
		.filter(|Rest| !Rest.is_empty())
		.unwrap_or(Base);

	format!("VSCode{}", Pascal(Trimmed))
}

fn Pascal(Text: &str) -> String {
	let mut Out = String::new();

	let mut Upper = true;

	for Character in Text.chars() {
		if Character.is_ascii_alphanumeric() {
			if Upper {
				Out.push(Character.to_ascii_uppercase());

				Upper = false;
			} else {
				Out.push(Character);
			}
		} else {
			Upper = true;
		}
	}

	Out
}

fn Host_Of(Relative: &str) -> String {
	let mut Parts = Relative.split('/');

	let First = Parts.next().unwrap_or("");

	if First == "Element" {
		return Parts.next().unwrap_or("Element").to_string();
	}

	if First == "Substrate" {
		return Parts.next().unwrap_or("Hosted").to_string();
	}

	String::from("Land")
}

fn Relative_To(Base: &Path, Path: &Path) -> Option<String> {
	Path.strip_prefix(Base)
		.ok()
		.map(|Relative| Relative.to_string_lossy().replace('\\', "/"))
}

use std::path::{Path, PathBuf};

#[derive(Default)]
struct Entry_Point_Collector {
	Out: Vec<String>,
}

impl<'a> Visit<'a> for Entry_Point_Collector {
	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		let Is_Entry_Point = match &It.key {
			PropertyKey::StaticIdentifier(Key) => {
				Key.name.as_str() == "entryPoint"
			},

			PropertyKey::StaticStringLiteral(Key) => {
				Key.value.as_str() == Some("entryPoint")
			},

			_ => false,
		};

		if Is_Entry_Point {
			if let Expression::StringLiteral(Lit) = &It.value {
				if let Some(Module) = Lit.value.as_str() {
					self.Out.push(Module.to_string());
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

#[derive(Default)]
struct Bootstrap_Import_Collector {
	Out: Vec<String>,
}

impl Bootstrap_Import_Collector {
	fn Spec(&mut self, Spec: Option<&str>) {
		if let Some(Raw) = Spec {
			if Raw.starts_with("./vs/") {
				self.Out.push(Raw.to_string());
			}
		}
	}
}

impl<'a> Visit<'a> for Bootstrap_Import_Collector {
	fn visit_import_declaration(&mut self, It: &ImportDeclaration<'a>) {
		self.Spec(It.source.value.as_str());

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_from_declaration(
		&mut self,

		It: &ExportFromDeclaration<'a>,
	) {
		self.Spec(It.source.value.as_str());

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It: &ExportAllDeclaration<'a>) {
		self.Spec(It.source.value.as_str());

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_import_expression(&mut self, It: &ImportExpression<'a>) {
		if let Expression::StringLiteral(Lit) = &It.source {
			self.Spec(Lit.value.as_str());
		}

		walk::walk_import_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ExportAllDeclaration,
		ExportFromDeclaration,
		Expression,
		ImportDeclaration,
		ImportExpression,
		ObjectProperty,
		PropertyKey,
	},
	Traverse::{Visit, walk},
};
