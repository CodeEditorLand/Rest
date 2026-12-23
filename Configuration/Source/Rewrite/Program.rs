//! # Rewrite::Program: typed programs placed by AST shape
//!
//! ## Contract
//!
//! - `Fn(Text: &str, Marker: &str, Steps: &[Step]) -> Outcome`: parses `<Text>`
//!   as a module, locates each step's `Find` shape and applies its `Place` edit
//!   through `Patch::Fn`.
//! - `Apply(Module: &str, Text: &str, Drag: Option<&Drag::Selectors>) ->
//!   Option<Effect>`: applies the `Checkpoint`, `Enablement`, `Configuration`
//!   or `Drag` set whose module suffix matches `<Module>`; `None` when no set
//!   owns it. The `Drag` set is rendered with the selector lists `Drag`
//!   supplies (empty when `None`).
//! - `Apply_Boot(Text: &str) -> Effect`: applies the `Boot` program set.
//! - The boot/enablement `__LAND_HOST_INVOKE__` placeholder resolves through
//!   the active `HostTemplate` `Invoke` binding, the bridge-installed
//!   `globalThis.__LAND_HOST__?.Invoke`; no Tauri global is hardcoded.
//! - `Boot()`, `Checkpoint()`, `Enablement()`, `Drag() -> &'static [Step]`: the
//!   program tables.
//! - `Fn(Text, Marker, Steps) -> Outcome`: applies a program set verbatim;
//!   `Fn_Values(Text, Marker, Steps, Values) -> Outcome` renders `Values` into
//!   each step's program first.
//! - `MUST` match each step's shape exactly once: zero hits is `Absent`, more
//!   than one is `Ambiguous` (mechanism: `Hits.len()` match).
//! - Refuses a module that does not parse, or a `Patch::Fn` refusal, as
//!   `Outcome::Refused` (mechanism: `Result`/`match`).
//! - Refuses a second application with `Outcome::AlreadyPresent` when a
//!   non-empty marker is already present (mechanism: `Text.contains`).
//! - Render helpers (`Render`, `Render_Program`, `Worker_*_Bootstrap`,
//!   `Sequential_Loader_For`, `Icon_*`, `OutputFolder_*`,
//!   `Substitute_Re_Export_*`, `Loader_Base_URL_For`, `Worker_URL_For`)
//!   substitute placeholders in the included `.ts` programs.
//! - Each program is read from the live payload directory
//!   (`RestPayloadDir/Program/<Path>.js`) when a watch session wrote it there,
//!   else the compile-time embedded copy (mechanism: `Live_Compiled`).
//!
//! ## Limits
//!
//! - A step's shape is matched by the node kinds in `Find` only; it does not
//!   check surrounding context beyond the shape.
//! - `Apply` matches a module by suffix only; it does not verify the module's
//!   directory.
//! - The marker text is part of the inserted program; `Fn` only checks for it
//!   and does not prepend it.
//! - Render helpers do plain string substitution and do not escape values.
//!
//! Cohesive mechanism: the program tables, `Find`/`Place`/`Step`, `Fn` and the
//! render helpers share one compiled-program include table and one AST
//! matcher; splitting would separate a program from the shape that places it.
//!
//! Because: the workbench patches are JavaScript programs and emitted shapes;
//! a program belongs in a `.ts` file and a match belongs to the AST the
//! compiler already has.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::SourceType;

use crate::Patch;

/// The placeholder a template program uses for the matched source text.
pub const Placeholder:&str = Store::Vocabulary::Marker::Program_Anchor;

/// What the compiler looks for: one AST shape named by identifiers.
#[derive(Debug, Clone, Copy)]
pub enum Find {
	/// The whole module (for `Prepend`).
	Module,

	/// `new <Callee>(...)`.
	New_Expression(&'static str),

	/// `<Callee>(...);` as an expression statement.
	Call_Statement(&'static str),

	/// `<Object>.<Property>(...);` as an expression statement.
	Member_Call_Statement(&'static str, &'static str),

	/// `const <Name> = await <Callee>(...);`.
	Variable_Await_Call(&'static str, &'static str),

	/// `const <Name> = await import(...);`.
	Variable_Await_Import(&'static str),

	/// `const <Name> = new <Callee>(...);`.
	Variable_New(&'static str, &'static str),

	/// A destructuring declaration naming `<Property>` from
	/// `await Promise.all(...)`.
	Variable_Promise(&'static str),

	/// A class method whose key is the identifier (`store(...) { ... }`).
	Method(&'static str),
}

/// Where the program goes relative to the match.
#[derive(Debug, Clone, Copy)]
pub enum Place {
	/// At the top of the module.
	Prepend,

	/// Before the matched statement.
	Before,

	/// After the matched statement.
	After,

	/// In place of the matched expression.
	Wrap,

	/// In place of the matched statement.
	Replace,
}

/// One program and where it goes.
#[derive(Debug, Clone, Copy)]
pub struct Step {
	/// The shape to match.
	pub Find:Find,

	/// Where the program goes relative to the match.
	pub Place:Place,

	/// The path of the program under `Program/` (the live copy's key).
	pub Path:&'static str,

	/// The embedded program source to place (fallback when no live copy).
	pub Program:&'static str,
}

/// What one application did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The programs were placed.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The shape matched nothing.
	Absent(String),

	/// The shape matched more than once.
	Ambiguous(String, usize),

	/// The module did not parse or the edit set was refused.
	Refused(String),
}

/// The `Boot` marker; its presence means the programs already ran.
pub const Boot_Marker:&str = Store::Vocabulary::Marker::Boot;

/// The `Checkpoint` marker; its presence means the programs already ran.
pub const Checkpoint_Marker:&str = Store::Vocabulary::Marker::Checkpoint;

/// The `Enablement` marker; its presence means the programs already ran.
pub const Enablement_Marker:&str = Store::Vocabulary::Marker::Enablement;

/// The `Configuration` marker; its presence means the program already ran.
pub const Configuration_Marker:&str =
	Store::Vocabulary::Marker::Override_Config;

/// The `Drag` marker; its presence means the program already ran.
pub const Drag_Marker:&str = Store::Vocabulary::Marker::Titlebar_Drag;

/// Include one compiled program module from `OUT_DIR/Rewrite/Program`.
macro_rules! Program {
	($Path:literal) => {
		crate::Rewrite::Compiled!("Program", $Path)
	};
}

/// Sibling modules (`Rewrite::Terminal`) include their compiled programs
/// through the same macro, so the include path has one spelling.
pub(crate) use Program;

/// Read one compiled program from the live payload directory when a watch
/// session wrote it there, else the embedded copy.
fn Live(Path:&str, Embedded:&'static str) -> String {
	crate::Rewrite::Live_Compiled("Program", Path, Embedded)
}

const Boot_Listeners:&str = Program!("Boot/Listeners");

const Boot_ResolveConfig:&str = Program!("Boot/ResolveConfig");

const Boot_Backfill:&str = Program!("Boot/Backfill");

const Boot_ImportModule:&str = Program!("Boot/ImportModule");

const Boot_ImportDone:&str = Program!("Boot/ImportDone");

const Boot_Main:&str = Program!("Boot/Main");

const Checkpoint_CP1:&str =
	Program!("Checkpoint/ElectronIPCMainProcessService");

const Checkpoint_CP2:&str =
	Program!("Checkpoint/NativeWorkbenchEnvironmentService");

const Checkpoint_CP3:&str = Program!("Checkpoint/SharedProcessService");

const Checkpoint_CP4:&str = Program!("Checkpoint/FileService");

const Checkpoint_PromiseAll:&str = Program!("Checkpoint/PromiseAll");

const Checkpoint_Workbench:&str = Program!("Checkpoint/Workbench");

const Enablement_Store:&str = Program!("Enablement/Store");

const Enablement_Remove:&str = Program!("Enablement/Remove");

const Enablement_Get:&str = Program!("Enablement/Get");

const Enablement_GetBoolean:&str = Program!("Enablement/GetBoolean");

const Enablement_GetNumber:&str = Program!("Enablement/GetNumber");

const Enablement_GetObject:&str = Program!("Enablement/GetObject");

const Configuration_Overlay:&str = Program!("Configuration/Overlay");

const Drag_Titlebar:&str = Program!("Drag/Titlebar");

const Worker_Classic_Import_Program:&str = Program!("Worker/ClassicImport");

/// The programs and shapes for `code/electron-browser/workbench/workbench.js`.
const Boot_Steps:[Step; 6] = [
	Step {
		Find:Find::Module,

		Place:Place::Prepend,

		Path:"Boot/Listeners",

		Program:Boot_Listeners,
	},
	Step {
		Find:Find::Variable_Await_Call(
			"configuration",
			"resolveWindowConfiguration",
		),

		Place:Place::Before,

		Path:"Boot/ResolveConfig",

		Program:Boot_ResolveConfig,
	},
	Step {
		Find:Find::Call_Statement("setupNLS"),

		Place:Place::Before,

		Path:"Boot/Backfill",

		Program:Boot_Backfill,
	},
	Step {
		Find:Find::Variable_Await_Import("result"),

		Place:Place::Before,

		Path:"Boot/ImportModule",

		Program:Boot_ImportModule,
	},
	Step {
		Find:Find::Variable_Await_Import("result"),

		Place:Place::After,

		Path:"Boot/ImportDone",

		Program:Boot_ImportDone,
	},
	Step {
		Find:Find::Member_Call_Statement("result", "main"),

		Place:Place::Replace,

		Path:"Boot/Main",

		Program:Boot_Main,
	},
];

/// The `Boot` programs and shapes.
pub fn Boot() -> &'static [Step] { &Boot_Steps }

/// The programs and shapes for
/// `workbench/electron-browser/desktop.main.js`.
const Checkpoint_Steps:[Step; 6] = [
	Step {
		Find:Find::New_Expression("ElectronIPCMainProcessService"),

		Place:Place::Wrap,

		Path:"Checkpoint/ElectronIPCMainProcessService",

		Program:Checkpoint_CP1,
	},
	Step {
		Find:Find::New_Expression("NativeWorkbenchEnvironmentService"),

		Place:Place::Wrap,

		Path:"Checkpoint/NativeWorkbenchEnvironmentService",

		Program:Checkpoint_CP2,
	},
	Step {
		Find:Find::New_Expression("SharedProcessService"),

		Place:Place::Wrap,

		Path:"Checkpoint/SharedProcessService",

		Program:Checkpoint_CP3,
	},
	Step {
		Find:Find::New_Expression("FileService"),

		Place:Place::Wrap,

		Path:"Checkpoint/FileService",

		Program:Checkpoint_CP4,
	},
	Step {
		Find:Find::Variable_Promise("agentsModeService"),

		Place:Place::Before,

		Path:"Checkpoint/PromiseAll",

		Program:Checkpoint_PromiseAll,
	},
	Step {
		Find:Find::Variable_New("workbench", "Workbench"),

		Place:Place::Before,

		Path:"Checkpoint/Workbench",

		Program:Checkpoint_Workbench,
	},
];

/// The `Checkpoint` programs and shapes.
pub fn Checkpoint() -> &'static [Step] { &Checkpoint_Steps }

/// The programs and shapes for `platform/storage/common/storage.js`: the
/// disabled-extensions bridge (`store`/`remove`) and the storage overlay reads
/// (`get`/`getBoolean`/`getNumber`/`getObject`), one set over one module.
const Enablement_Steps:[Step; 6] = [
	Step {
		Find:Find::Method("store"),

		Place:Place::Before,

		Path:"Enablement/Store",

		Program:Enablement_Store,
	},
	Step {
		Find:Find::Method("remove"),

		Place:Place::Before,

		Path:"Enablement/Remove",

		Program:Enablement_Remove,
	},
	Step {
		Find:Find::Method("get"),

		Place:Place::Before,

		Path:"Enablement/Get",

		Program:Enablement_Get,
	},
	Step {
		Find:Find::Method("getBoolean"),

		Place:Place::Before,

		Path:"Enablement/GetBoolean",

		Program:Enablement_GetBoolean,
	},
	Step {
		Find:Find::Method("getNumber"),

		Place:Place::Before,

		Path:"Enablement/GetNumber",

		Program:Enablement_GetNumber,
	},
	Step {
		Find:Find::Method("getObject"),

		Place:Place::Before,

		Path:"Enablement/GetObject",

		Program:Enablement_GetObject,
	},
];

/// The `Enablement` programs and shapes; the set is named `storage` in `Sets`
/// because its module is the storage service and it carries the overlay reads
/// too.
pub fn Enablement() -> &'static [Step] { &Enablement_Steps }

/// The programs and shapes for the two `IConfigurationService` implementations.
const Configuration_Steps:[Step; 1] = [Step {
	Find:Find::Method("getValue"),

	Place:Place::Before,

	Path:"Configuration/Overlay",

	Program:Configuration_Overlay,
}];

/// The `Configuration` programs and shapes.
pub fn Configuration() -> &'static [Step] { &Configuration_Steps }

/// The programs and shapes for the titlebar parts: one module-level program
/// that stamps the Tauri drag region as the workbench mounts its titlebar.
const Drag_Steps:[Step; 1] = [Step {
	Find:Find::Module,

	Place:Place::Prepend,

	Path:"Drag/Titlebar",

	Program:Drag_Titlebar,
}];

/// The `Drag` programs and shapes.
pub fn Drag() -> &'static [Step] { &Drag_Steps }

/// What a program set asks its caller to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
	/// The programs were placed; the module's new text.
	Rewritten(String),

	/// The marker was already present; the module is correct as is.
	Satisfied,

	/// The set could not be applied; the reason, named.
	Refused(String),
}

impl Effect {
	/// Map one outcome to the effect its caller acts on.
	fn Of(Name:&str, Outcome:Outcome) -> Self {
		match Outcome {
			Outcome::Rewritten(Each) => Effect::Rewritten(Each),

			Outcome::AlreadyPresent => Effect::Satisfied,

			Outcome::Absent(Each) => {
				Effect::Refused(format!(
					"the {Name} shape `{Each}` was not found"
				))
			},

			Outcome::Ambiguous(Each, Count) => {
				Effect::Refused(format!(
					"the {Name} shape `{Each}` occurs {Count} times"
				))
			},

			Outcome::Refused(Cause) => {
				Effect::Refused(format!("the {Name} programs refused: {Cause}"))
			},
		}
	}
}

/// The module suffixes a program set owns: suffix, name, marker, steps.
const Sets:[(&str, &str, &str, fn() -> &'static [Step]); 6] = [
	(
		"workbench/electron-browser/desktop.main.js",
		"checkpoint",
		Checkpoint_Marker,
		Checkpoint,
	),
	(
		"platform/storage/common/storage.js",
		"storage",
		Enablement_Marker,
		Enablement,
	),
	(
		"platform/configuration/common/configurationService.js",
		"configuration",
		Configuration_Marker,
		Configuration,
	),
	(
		"workbench/services/configuration/browser/configurationService.js",
		"configuration",
		Configuration_Marker,
		Configuration,
	),
	(
		"workbench/browser/parts/titlebar/titlebarPart.js",
		"drag",
		Drag_Marker,
		Drag,
	),
	("sessions/browser/parts/titlebarPart.js", "drag", Drag_Marker, Drag),
];

/// Apply the program set that owns `Module`, if one does.
pub fn Apply(
	Module:&str,

	Text:&str,

	Drag:Option<&crate::Rewrite::Drag::Selectors>,
) -> Option<Effect> {
	let Entry = Sets.iter().find(|(Suffix, ..)| Module.ends_with(Suffix))?;

	let (_, Name, Marker, Steps) = *Entry;

	match Name {
		"drag" => {
			let Empty = crate::Rewrite::Drag::Selectors::default();

			let Values = crate::Rewrite::Drag::Values(match Drag {
				Some(Each) => Each,

				None => &Empty,
			});

			let Pairs:[(&str, &str); 2] = [
				(Values[0].0, Values[0].1.as_str()),
				(Values[1].0, Values[1].1.as_str()),
			];

			Some(Effect::Of(Name, Fn_Values(Text, Marker, Steps(), &Pairs)))
		},

		_ => Some(Effect::Of(Name, Fn(Text, Marker, Steps()))),
	}
}

/// Apply the `Boot` programs to the loader's module, after the loader rewrite.
pub fn Apply_Boot(Text:&str) -> Effect {
	Effect::Of("boot", Fn(Text, Boot_Marker, Boot()))
}

/// The tree-relative modules the program sets own (the one table `Apply`
/// reads), for a live watch to recompile from source before realising.
pub fn Owned_Modules() -> Vec<String> {
	Sets.iter().map(|(Suffix, ..)| format!("vs/{Suffix}")).collect()
}

/// Apply one program set to a module.
pub fn Fn(Text:&str, Marker:&str, Steps:&[Step]) -> Outcome {
	Fn_Values(Text, Marker, Steps, &[])
}

/// Apply one program set to a module, rendering `Values` into every step's
/// program before it is placed.
pub fn Fn_Values(
	Text:&str,

	Marker:&str,

	Steps:&[Step],

	Values:&[(&str, &str)],
) -> Outcome {
	if !Marker.is_empty() && Text.contains(Marker) {
		return Outcome::AlreadyPresent;
	}

	let Alloc = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Alloc, Text, SourceType::mjs());

	if Parsed.diagnostics.has_errors() {
		return Outcome::Refused(String::from("the module does not parse"));
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for Step in Steps {
		let Hits = Locate(&Parsed.program, Text, &Step.Find);

		match Hits.len() {
			0 => {
				return Outcome::Absent(Describe(&Step.Find));
			},

			1 => {},

			More => {
				return Outcome::Ambiguous(Describe(&Step.Find), More);
			},
		}

		let (Start, End) = Hits[0];

		let Anchor = match Step.Place {
			Place::Wrap => &Text[Start..End],

			Place::Replace => Text[Start..End].trim_end().trim_end_matches(';'),

			_ => "",
		};

		let Program =
			Render_Program(&Live(Step.Path, Step.Program), Anchor, Values);

		let (Start, End, Replacement) = match Step.Place {
			Place::Prepend => (0usize, 0usize, format!("{}\n", Program)),

			Place::Before => (Start, Start, format!("{}\n", Program)),

			Place::After => (End, End, format!("\n{}", Program)),

			Place::Wrap => {
				(
					Start,
					End,
					Program.trim_end().trim_end_matches(';').to_string(),
				)
			},

			Place::Replace => (Start, End, Program.trim_end().to_string()),
		};

		Edits.push(Patch::Edit {
			End,

			Expected:Text[Start..End].to_string(),

			Replacement,

			Start,
		});
	}

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Outcome::Rewritten(Each),

		Err(Each) => {
			Outcome::Refused(format!("the program patch was refused: {Each:?}"))
		},
	}
}

/// The placeholder the boot programs use for the host template's `Invoke`
/// binding; `Template` substitutes it from the active `HostTemplate` row.
pub const Host_Invoke_Token:&str = "__LAND_HOST_INVOKE__";

/// The `Invoke` binding expression of the active host template (or the
/// bridge-provided host seam when no active template or no `Invoke` binding
/// exists).
///
/// The binding names `globalThis.__LAND_HOST__`, the host object the route's
/// Sky bridge installs before the workbench boots: the Tauri host on the
/// default route, the `Vine.RendererService` bridge on `VineGRPC`/`VineGRPCWeb`
/// and the browser host on a browser route. No Tauri global is probed here.
pub fn Host_Invoke_Expression() -> String {
	let Template = Store::Host::Template::Defaults()
		.into_iter()
		.find(|Each| Each.State == "Active");

	match Template.and_then(|Each| {
		Store::Host::Template::Binding_For(&Each, "Invoke").map(String::from)
	}) {
		Some(Expr) => format!("({Expr})"),

		None => {
			String::from("(globalThis.__LAND_HOST__?.Invoke)")
		},
	}
}

/// Substitute the matched source text for the template placeholder, and the
/// host invoke token for the active host template's `Invoke` binding.
///
/// The compiled program keeps its leading comment header (`// @ts-nocheck`
/// and the JSDoc block); that header is dropped first so an expression-shaped
/// program (`Icon/JoinShape`) splices as its bare expression and the anchor
/// matches the compiled module.
fn Template(Program:&str, Anchor:&str) -> String {
	let Program = Strip_Header(Program);

	Program
		.replace(Placeholder, Anchor)
		.replace(Host_Invoke_Token, &Host_Invoke_Expression())
}

/// Drop the leading comment header of a compiled program.
fn Strip_Header(Program:&str) -> &str {
	let mut Rest = Program.trim_start();

	loop {
		if Rest.starts_with("//") {
			Rest = match Rest.find('\n') {
				Some(At) => Rest[At + 1..].trim_start(),

				None => "",
			};
		} else if Rest.starts_with("/*") {
			Rest = match Rest.find("*/") {
				Some(At) => Rest[At + 2..].trim_start(),

				None => Rest,
			};
		} else {
			break;
		}
	}

	Rest
}

/// Render one program expression: substitute the anchor and named values, then
/// drop the trailing `;` a statement program carries so it can stand in an
/// expression position.
pub fn Render(Program:&str, Anchor:&str, Values:&[(&str, &str)]) -> String {
	Render_Program(Program, Anchor, Values)
		.trim_end()
		.trim_end_matches(';')
		.to_string()
}

/// Render one whole program module: substitute the anchor and named values and
/// keep the trailing `;` of the last statement.
pub fn Render_Program(
	Program:&str,

	Anchor:&str,

	Values:&[(&str, &str)],
) -> String {
	let mut Out = Template(Program, Anchor);

	for (Token, Value) in Values {
		Out = Out.replace(Token, Value);
	}

	Out
}

/// The sequential loader module for one import list (from
/// `Sequential/Loader.ts`).
pub fn Sequential_Loader_For(Imports:&[String]) -> String {
	let List =
		serde_json::to_string(Imports).unwrap_or_else(|_| String::from("[]"));

	let Count = Imports.len().to_string();

	Render_Program(
		&Live("Sequential/Loader", Program!("Sequential/Loader")),
		"",
		&[("__LAND_IMPORTS__", &List), ("__LAND_COUNT__", &Count)],
	)
}

/// The module-worker bootstrap for one entry and script list (from
/// `Worker/ModuleBootstrap.ts`).
pub fn Worker_Module_Bootstrap(Entry:&str, Scripts:&[String]) -> String {
	let Lines = Script_Lines(
		&Live("Worker/ModuleImport", Program!("Worker/ModuleImport")),
		Entry,
		Scripts,
	);

	Fill_Scripts(
		&Live("Worker/ModuleBootstrap", Program!("Worker/ModuleBootstrap")),
		&Lines,
	)
}

/// The classic-worker bootstrap for one entry and script list (from
/// `Worker/ClassicBootstrap.ts`).
pub fn Worker_Classic_Bootstrap(Entry:&str, Scripts:&[String]) -> String {
	let Lines = Script_Lines(
		&Live("Worker/ClassicImport", Worker_Classic_Import_Program),
		Entry,
		Scripts,
	);

	Fill_Scripts(
		&Live("Worker/ClassicBootstrap", Program!("Worker/ClassicBootstrap")),
		&Lines,
	)
}

/// The shared-worker bootstrap for one entry (from
/// `Worker/SharedBootstrap.ts`).
pub fn Worker_Shared_Bootstrap(Entry:&str) -> String {
	let Lines = Script_Lines(
		&Live("Worker/ClassicImport", Worker_Classic_Import_Program),
		Entry,
		&[],
	);

	Fill_Scripts(
		&Live("Worker/SharedBootstrap", Program!("Worker/SharedBootstrap")),
		&Lines,
	)
}

/// One line per script, then the entry, rendered from an import program.
fn Script_Lines(Program:&str, Entry:&str, Scripts:&[String]) -> String {
	let mut Lines:Vec<String> = Vec::new();

	for Each in Scripts {
		Lines.push(
			Render_Program(Program, "", &[("__LAND_ENTRY__", Each)])
				.trim()
				.to_string(),
		);
	}

	Lines.push(
		Render_Program(Program, "", &[("__LAND_ENTRY__", Entry)])
			.trim()
			.to_string(),
	);

	Lines.join("\n")
}

/// Substitute the script lines for the bootstrap's `__LAND_SCRIPTS__`
/// placeholder.
fn Fill_Scripts(Program:&str, Lines:&str) -> String {
	let Text = Program.trim_end();

	Text.replace("__LAND_SCRIPTS__;", Lines).replace("__LAND_SCRIPTS__", Lines)
}

/// One bare re-export statement (from `Substitute/ReExportBare.ts`).
pub fn Substitute_Re_Export_Bare(Original:&str, Specifier:&str) -> String {
	Render_Program(
		&Live("Substitute/ReExportBare", Program!("Substitute/ReExportBare")),
		"",
		&[("__LAND_ORIGINAL__", Original), ("__LAND_SPECIFIER__", Specifier)],
	)
}

/// One aliased re-export statement (from `Substitute/ReExportAlias.ts`).
pub fn Substitute_Re_Export_Alias(
	Replacement:&str,

	Original:&str,

	Specifier:&str,
) -> String {
	Render_Program(
		&Live("Substitute/ReExportAlias", Program!("Substitute/ReExportAlias")),
		"",
		&[
			("__LAND_REPLACEMENT__", Replacement),
			("__LAND_ORIGINAL__", Original),
			("__LAND_SPECIFIER__", Specifier),
		],
	)
}

/// The default re-export statement (from `Substitute/ReExportDefault.ts`).
pub fn Substitute_Re_Export_Default(Specifier:&str) -> String {
	Render_Program(
		&Live(
			"Substitute/ReExportDefault",
			Program!("Substitute/ReExportDefault"),
		),
		"",
		&[("__LAND_SPECIFIER__", Specifier)],
	)
}

/// The loader base URL for one application path (from `Loader/BaseURL.ts`).
pub fn Loader_Base_URL_For(Application:&str) -> String {
	Render(
		&Live("Loader/BaseURL", Program!("Loader/BaseURL")),
		"",
		&[("__LAND_APPLICATION__", Application)],
	)
}

/// One worker entry URL for one application path and resolved entry (from
/// `Worker/URL.ts`).
pub fn Worker_URL_For(Application:&str, Entry:&str) -> String {
	Render(
		&Live("Worker/URL", Program!("Worker/URL")),
		"",
		&[("__LAND_APPLICATION__", Application), ("__LAND_ENTRY__", Entry)],
	)
}

/// The icon URL rewrite chain for one placement (from `Icon/Chain.ts`).
pub fn Icon_Chain_For(
	Scheme:&str,

	Application:&str,

	Extension:&str,

	File_Scheme:&str,
) -> String {
	let Escape = |Each:&str| Each.replace('/', "\\/");

	let App_Escaped = Escape(Application.trim_start_matches('/'));

	let Scheme_Escaped = Escape(Scheme);

	let File_Escaped = Escape(File_Scheme);

	Render(
		&Live("Icon/Chain", Program!("Icon/Chain")),
		"",
		&[
			("__LAND_SCHEME__", Scheme_Escaped.as_str()),
			("__LAND_APP_ESCAPED__", App_Escaped.as_str()),
			("__LAND_APPLICATION__", Application),
			("__LAND_EXTENSION__", Extension),
			("__LAND_FILE_SCHEME__", File_Escaped.as_str()),
		],
	)
}

/// The output-folder promise shape (from `OutputFolder/Shape.ts`).
pub fn OutputFolder_Shape() -> String {
	Render(
		&Live("OutputFolder/Shape", Program!("OutputFolder/Shape")),
		"",
		&[("__LAND_UNDEFINED__", "undefined")],
	)
}

/// The output-folder rejection handler (from `OutputFolder/Catch.ts`).
pub fn OutputFolder_Catch_Handler() -> String {
	Render(
		&Live("OutputFolder/Catch", Program!("OutputFolder/Catch")),
		"",
		&[("__LAND_UNDEFINED__", "undefined")],
	)
}

/// The icon rules join expression for one collection name (from
/// `Icon/JoinShape.ts`).
pub fn Icon_Join_Shape(Subject:&str) -> String {
	Render(&Live("Icon/JoinShape", Program!("Icon/JoinShape")), Subject, &[])
}

/// A readable name for the shape, used in the refusal message.
fn Describe(Find:&Find) -> String {
	match Find {
		Find::Module => String::from("the module"),

		Find::New_Expression(Callee) => format!("new {Callee}(...)"),

		Find::Call_Statement(Callee) => format!("{Callee}(...)"),

		Find::Member_Call_Statement(Object, Property) => {
			format!("{Object}.{Property}(...)")
		},

		Find::Variable_Await_Call(Name, Callee) => {
			format!("const {Name} = await {Callee}(...)")
		},

		Find::Variable_Await_Import(Name) => {
			format!("const {Name} = await import(...)")
		},

		Find::Variable_New(Name, Callee) => {
			format!("const {Name} = new {Callee}(...)")
		},

		Find::Variable_Promise(Property) => {
			format!("a destructuring of Promise.all naming {Property}")
		},

		Find::Method(Name) => format!("the method {Name}(...)"),
	}
}

/// The byte spans of the nodes matching one shape.
fn Locate(
	Program:&oxc_ast::ast::Program<'_>,

	Text:&str,

	Find:&Find,
) -> Vec<(usize, usize)> {
	match Find {
		Find::Module => {
			return vec![(0, Text.len())];
		},

		_ => {},
	}

	let mut Matcher = Matcher { Find:*Find, Hits:Vec::new() };

	Matcher.visit_program(Program);

	Matcher.Hits
}

/// The visitor that collects the spans of the nodes matching one shape.
struct Matcher {
	/// The shape to match.
	Find:Find,

	/// The byte spans recorded so far.
	Hits:Vec<(usize, usize)>,
}

impl<'a> Visit<'a> for Matcher {
	fn visit_expression_statement(&mut self, It:&ExpressionStatement<'a>) {
		if let Expression::CallExpression(Call) = &It.expression {
			match self.Find {
				Find::Call_Statement(Callee) => {
					if let Expression::Identifier(Ident) = &Call.callee {
						if Ident.name.as_str() == Callee {
							self.Hits.push((
								It.span.start as usize,
								It.span.end as usize,
							));
						}
					}
				},

				Find::Member_Call_Statement(Object, Property) => {
					match &Call.callee {
						Expression::StaticMemberExpression(Member) => {
							match &Member.object {
								Expression::Identifier(Ident) => {
									if Ident.name.as_str() == Object
										&& Member.property.name.as_str()
											== Property
									{
										self.Hits.push((
											It.span.start as usize,
											It.span.end as usize,
										));
									}
								},

								_ => {},
							}
						},

						_ => {},
					}
				},

				_ => {},
			}
		}

		walk::walk_expression_statement(self, It);
	}

	fn visit_variable_declaration(&mut self, It:&VariableDeclaration<'a>) {
		if It.declarations.len() == 1 {
			let Declarator = &It.declarations[0];

			if let Some(Init) = &Declarator.init {
				if Matches_Declaration(&self.Find, &Declarator.id, Init) {
					self.Hits
						.push((It.span.start as usize, It.span.end as usize));
				}
			}
		}

		walk::walk_variable_declaration(self, It);
	}

	fn visit_new_expression(&mut self, It:&NewExpression<'a>) {
		if let Find::New_Expression(Callee) = self.Find {
			if let Expression::Identifier(Ident) = &It.callee {
				if Ident.name.as_str() == Callee {
					self.Hits
						.push((It.span.start as usize, It.span.end as usize));
				}
			}
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_method_definition(
		&mut self,

		It:&oxc_ast::ast::MethodDefinition<'a>,
	) {
		if let Find::Method(Name) = self.Find {
			match &It.key {
				oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
					if Ident.name.as_str() == Name {
						if let Some(Body) = &It.value.body {
							let Start = Body.span.start as usize + 1;

							self.Hits.push((Start, Start));
						}
					}
				},

				_ => {},
			}
		}

		walk::walk_method_definition(self, It);
	}
}

/// Whether a declarator's binding and initializer match the shape.
fn Matches_Declaration(
	Find:&Find,

	Pattern:&BindingPattern<'_>,

	Init:&Expression<'_>,
) -> bool {
	match Find {
		Find::Variable_Await_Call(Name, Callee) => {
			match Binding_Name(Pattern) {
				Some(Each) if Each == *Name => {},

				_ => {
					return false;
				},
			}

			match Await_Call(Init) {
				Some(Call) => {
					match &Call.callee {
						Expression::Identifier(Ident) => {
							Ident.name.as_str() == *Callee
						},

						_ => false,
					}
				},

				None => false,
			}
		},

		Find::Variable_Await_Import(Name) => {
			match Binding_Name(Pattern) {
				Some(Each) if Each == *Name => {},

				_ => {
					return false;
				},
			}

			match Init {
				Expression::AwaitExpression(Await) => {
					match &Await.argument {
						Expression::ImportExpression(_) => true,

						_ => false,
					}
				},

				_ => false,
			}
		},

		Find::Variable_New(Name, Callee) => {
			match Binding_Name(Pattern) {
				Some(Each) if Each == *Name => {},

				_ => {
					return false;
				},
			}

			match Init {
				Expression::NewExpression(New) => {
					match &New.callee {
						Expression::Identifier(Ident) => {
							Ident.name.as_str() == *Callee
						},

						_ => false,
					}
				},

				_ => false,
			}
		},

		Find::Variable_Promise(Property) => {
			match Await_Call(Init) {
				Some(Call) => {
					(match &Call.callee {
						Expression::StaticMemberExpression(Member) => {
							match &Member.object {
								Expression::Identifier(Ident) => {
									Ident.name.as_str() == "Promise"
										&& Member.property.name.as_str()
											== "all"
								},

								_ => false,
							}
						},

						_ => false,
					}) && Pattern_Names(Pattern, Property)
				},

				None => false,
			}
		},

		_ => false,
	}
}

/// The binding identifier of a simple declarator.
fn Binding_Name<'s>(Pattern:&'s BindingPattern<'_>) -> Option<&'s str> {
	match Pattern {
		BindingPattern::BindingIdentifier(Ident) => Some(Ident.name.as_str()),

		_ => None,
	}
}

/// The call inside `await <call>`.
fn Await_Call<'a, 'b>(
	Init:&'b Expression<'a>,
) -> Option<&'b CallExpression<'a>> {
	match Init {
		Expression::AwaitExpression(Await) => {
			match &Await.argument {
				Expression::CallExpression(Call) => Some(Call),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Whether a destructuring pattern names the property at any depth.
fn Pattern_Names(Pattern:&BindingPattern<'_>, Property:&str) -> bool {
	match Pattern {
		BindingPattern::ObjectPattern(Object) => Object_Names(Object, Property),

		BindingPattern::ArrayPattern(Array) => {
			for Element in &Array.elements {
				let Element = match Element {
					ArrayPatternElement::Elision(_) => continue,

					_ => Element,
				};

				if let ArrayPatternElement::ObjectPattern(Object) = Element {
					if Object_Names(Object, Property) {
						return true;
					}
				}
			}

			false
		},

		_ => false,
	}
}

/// Whether an object pattern's keys name the property.
fn Object_Names(Object:&ObjectPattern<'_>, Property:&str) -> bool {
	for Each in &Object.properties {
		match &Each.key {
			oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
				if Ident.name.as_str() == Property {
					return true;
				}
			},

			oxc_ast::ast::PropertyKey::StringLiteral(Text) => {
				if Text.value.as_str() == Some(Property) {
					return true;
				}
			},

			_ => {},
		}
	}

	false
}

/// Keep the otherwise unused `MemberExpression` import referenced.
#[allow(dead_code)]
fn _Member_Guard(_Each:&MemberExpression<'_>) {}
