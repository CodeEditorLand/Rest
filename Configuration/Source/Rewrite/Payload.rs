//! # Rewrite::Payload: the shell-reality payloads Rest prepends to the workbench
//!
//! ## Contract
//!
//! - `Entry`: one payload - its name, the module suffixes it targets, its
//!   build-time marker, the compiled program it prepends, and whether it is a
//!   UI/rendering payload (`UI`, skipped under `DisableUIFixes`).
//! - `Entries() -> Vec<Entry>`: the declared order the payloads prepend in,
//!   with each program read from the live payload directory (`RestPayloadDir`,
//!   set by `Rest Watch` and by `Server::Polyfill` for the tree build) when
//!   that file exists, else the embedded string. Entry payloads target both
//!   workbench entries (`vs/code/browser/workbench/workbench.js` and
//!   `vs/code/electron-browser/workbench/workbench.js`). The last four are the
//!   shell polyfill bundles (`Polyfill/Telemetry`, `Process`, `FileProtocol`,
//!   `IPCRenderer`) bundled by `Server::Polyfill` from `Rewrite/Polyfill/*.ts`
//!   at tree-build time (not embedded; a missing payload dir leaves them
//!   empty); they are wire-level (`UI` false) and skipped only by `Disable`.
//! - `Accessor_Text() -> String`: the standalone `CELExposeAccessor` module
//!   (embedded from `Payload/CELExposeAccessor.ts`, live when the watch
//!   compiled it), written to the tree by `Expose::Files` rather than
//!   prepended to a workbench entry.
//! - `Apply(Module, Text, Skip, SkipUI) -> Option<Effect>`:
//!   - `None` when `Skip` is set (the master `Disable` gate: vanilla tree) or
//!     no entry names `<Module>`;
//!   - for each matching entry in declared order: a `UI` entry is skipped when
//!     `SkipUI` is set; an entry whose marker is already in `<Text>` is left
//!     alone; otherwise `\n/* <Marker> */\n<Program>\n` is prepended in
//!     declared order;
//!   - `Effect::Rewritten` when at least one entry was prepended,
//!     `Effect::Satisfied` when every matching entry's marker was already
//!     present.
//! - `Files(Root, Skip, SkipUI) -> Report`: walks `<Root>` for the stylesheet
//!   payloads and appends each matching sheet once (marker guarded):
//!   `editor/browser/**/*.css` gets the editor GPU-layer sheet,
//!   `workbench/contrib/terminal/browser/media/*.css` gets the terminal
//!   GPU-layer sheet. It also applies the webview shell patches to the owned
//!   `pre/index.html`; a `Webview::Effect::Refused` reason is recorded in
//!   `Report.Refused` (with the file) rather than counted `Unchanged`.
//! - `MUST NOT` prepend a program twice: the marker comment is the evidence
//!   (mechanism: `Text.contains`).
//!
//! ## Limits
//!
//! - `Apply` matches modules by suffix only; it does not verify the module's
//!   directory.
//! - `Files` does not parse CSS: it appends the declared sheet verbatim and
//!   checks the marker as text.
//! - The payload programs run at module evaluation; a failure inside one is
//!   swallowed by the program itself, not by this module.
//!
//! Because: these are WKWebView/Tauri shell-reality behaviours (polyfills,
//! compositor hints, titlebar geometry, eager boot, telemetry off) that belong
//! to the product tree, not to a Sky page or a Mountain init script - the
//! Server route serves the Rest tree directly and never loads Sky.

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Program::Effect;

/// One payload Rest prepends to a workbench entry module.
pub struct Entry {
	/// The payload name, as reported in refusals and diagnostics.
	pub Name:&'static str,

	/// The module suffixes this payload targets.
	pub Modules:&'static [&'static str],

	/// The build-time marker that proves the payload already landed.
	pub Marker:&'static str,

	/// The compiled program text prepended to the module (embedded, or read
	/// from the live payload directory in a `Rest Watch` session).
	pub Program:Cow<'static, str>,

	/// Whether this is a UI/rendering payload, skipped under `DisableUIFixes`.
	pub UI:bool,
}

/// Both workbench entry modules: the browser entry (Server route, Sky static
/// routes) and the Electron desktop entry.
const Workbench_Entries:&[&str] = &[
	"vs/code/browser/workbench/workbench.js",
	"vs/code/electron-browser/workbench/workbench.js",
];

/// Include one compiled payload program from
/// `OUT_DIR/Rewrite/Program/Payload`.
macro_rules! Payload {
	($Path:literal) => {
		include_str!(concat!(
			env!("OUT_DIR"),
			"/Rewrite/Program/Payload/",
			$Path,
			".js"
		))
	};
}

// The shell polyfill bundles are not embedded here: `Server::Polyfill`
// bundles `Rewrite/Polyfill/*.ts` into the tree's `rewrite/Polyfill/` at
// tree-build time (and `Rest Watch` into its dev payload dir), read through
// `RestPayloadDir` by `Entries()`. Keeping them out of the binary is what
// makes `cargo build -p Rest` independent of `Wind/Target`.

const WebView:&str = Payload!("WebViewPolyfills");

const Lazy_Paint:&str = Payload!("DisableLazyPaint");

const Interactivity:&str = Payload!("WorkbenchInteractivity");

const Paint_Prime:&str = Payload!("WorkbenchPaintPrime");

const Mac_Titlebar:&str = Payload!("MacTitlebarOffset");

const Part_Z:&str = Payload!("PartZIndex");

const Telemetry_Off:&str = Payload!("TelemetryConsentOff");

const Polling:&str = Payload!("StripBackgroundPolling");

const Eager_Lifecycle:&str = Payload!("EagerLifecyclePhase");

const Eager_Activation:&str = Payload!("EagerExtensionActivation");

const Eager_Idle:&str = Payload!("EagerIdleValue");

const Accessor_Module:&str = Payload!("CELExposeAccessor");

const Editor_GPU:&str = include_str!("Style/EditorGPULayer.css");

const Terminal_GPU:&str = include_str!("Style/TerminalGPULayer.css");

/// The payload table, in the order the programs prepend.
const Payload_Table:[Entry; 15] = [
	Entry {
		Name:"WebViewPolyfills",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_WebView,

		Program:Cow::Borrowed(WebView),

		UI:false,
	},
	Entry {
		Name:"DisableLazyPaint",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Lazy_Paint,

		Program:Cow::Borrowed(Lazy_Paint),

		UI:true,
	},
	Entry {
		Name:"WorkbenchInteractivity",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Interactivity,

		Program:Cow::Borrowed(Interactivity),

		UI:true,
	},
	Entry {
		Name:"WorkbenchPaintPrime",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Paint_Prime,

		Program:Cow::Borrowed(Paint_Prime),

		UI:true,
	},
	Entry {
		Name:"MacTitlebarOffset",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Mac_Titlebar,

		Program:Cow::Borrowed(Mac_Titlebar),

		UI:false,
	},
	Entry {
		Name:"PartZIndex",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Part_Z,

		Program:Cow::Borrowed(Part_Z),

		UI:true,
	},
	Entry {
		Name:"TelemetryConsentOff",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Telemetry_Off,

		Program:Cow::Borrowed(Telemetry_Off),

		UI:false,
	},
	Entry {
		Name:"StripBackgroundPolling",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polling,

		Program:Cow::Borrowed(Polling),

		UI:false,
	},
	Entry {
		Name:"EagerLifecyclePhase",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Eager_Lifecycle,

		Program:Cow::Borrowed(Eager_Lifecycle),

		UI:false,
	},
	Entry {
		Name:"EagerExtensionActivation",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Eager_Activation,

		Program:Cow::Borrowed(Eager_Activation),

		UI:false,
	},
	Entry {
		Name:"EagerIdleValue",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Eager_Idle,

		Program:Cow::Borrowed(Eager_Idle),

		UI:true,
	},
	Entry {
		Name:"PolyfillTelemetry",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_Telemetry,

		Program:Cow::Borrowed(""),

		UI:false,
	},
	Entry {
		Name:"PolyfillProcess",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_Process,

		Program:Cow::Borrowed(""),

		UI:false,
	},
	Entry {
		Name:"PolyfillFileProtocol",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_File_Protocol,

		Program:Cow::Borrowed(""),

		UI:false,
	},
	Entry {
		Name:"PolyfillIPCRenderer",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_IPC,

		Program:Cow::Borrowed(""),

		UI:false,
	},
];

/// The live payload directory (`RestPayloadDir`), when a watch session sets
/// it. Programs are read from disk per call so an edited polyfill or payload
/// program takes effect on the next transform without rebuilding Rest.
pub fn Live_Dir() -> Option<PathBuf> {
	std::env::var("RestPayloadDir")
		.ok()
		.map(PathBuf::from)
		.filter(|Each| !Each.as_os_str().is_empty())
}

/// Where one entry's live program lives inside the payload directory.
fn Live_Path(Dir:&Path, Name:&str) -> PathBuf {
	match Name.strip_prefix("Polyfill") {
		Some(Rest) => Dir.join("Polyfill").join(format!("{Rest}.js")),

		None => Dir.join("Program").join("Payload").join(format!("{Name}.js")),
	}
}

/// The standalone `CELExposeAccessor` module text, live when the watch compiled
/// it (`Program/Payload/CELExposeAccessor.js`), else the embedded copy.
pub fn Accessor_Text() -> String {
	crate::Rewrite::Live_Compiled(
		"Payload",
		"CELExposeAccessor",
		Accessor_Module,
	)
}

/// The payload table, in declared order, with live programs overlaid when the
/// payload directory holds them.
pub fn Entries() -> Vec<Entry> {
	let Live = Live_Dir();

	Payload_Table
		.iter()
		.map(|Each| {
			let mut Program = Each.Program.clone();

			if let Some(Dir) = &Live {
				if let Ok(Text) =
					std::fs::read_to_string(Live_Path(Dir, Each.Name))
				{
					Program = Cow::Owned(Text);
				}
			}

			Entry {
				Name:Each.Name,

				Modules:Each.Modules,

				Marker:Each.Marker,

				Program,

				UI:Each.UI,
			}
		})
		.collect()
}

/// One stylesheet payload: the path predicate, the marker and the sheet text.
struct Sheet {
	/// The sheet file name in the live payload directory (`Style/<Name>.css`).
	Name:&'static str,

	/// Whether the module path is owned by this sheet.
	Owns:fn(&str) -> bool,

	/// The build-time marker that proves the sheet already landed.
	Marker:&'static str,

	/// The sheet text appended to the owned file.
	Text:&'static str,
}

/// The sheet text: live from `Live/Style/<Name>.css` when present, else the
/// embedded sheet.
fn Sheet_Text(Sheet:&Sheet, Live:Option<&Path>) -> String {
	if let Some(Dir) = Live {
		if let Ok(Text) = std::fs::read_to_string(
			Dir.join("Style").join(format!("{}.css", Sheet.Name)),
		) {
			return Text;
		}
	}

	Sheet.Text.to_string()
}

/// Whether `Module` is an `editor/browser/**/*.css` sheet.
fn Editor_Owns(Module:&str) -> bool {
	Module.contains("/editor/browser/") && Module.ends_with(".css")
}

/// Whether `Module` is a terminal media stylesheet.
fn Terminal_Owns(Module:&str) -> bool {
	Module.contains("/workbench/contrib/terminal/browser/media/")
		&& Module.ends_with(".css")
}

/// The stylesheet payload table.
const Sheet_Table:[Sheet; 2] = [
	Sheet {
		Name:"EditorGPULayer",

		Owns:Editor_Owns,

		Marker:Store::Vocabulary::Marker::Payload_Editor_GPU,

		Text:Editor_GPU,
	},
	Sheet {
		Name:"TerminalGPULayer",

		Owns:Terminal_Owns,

		Marker:Store::Vocabulary::Marker::Payload_Terminal_GPU,

		Text:Terminal_GPU,
	},
];

/// Whether one payload entry targets `Module`.
fn Targets(Entry:&Entry, Module:&str) -> bool {
	Entry.Modules.iter().any(|Suffix| Module.ends_with(Suffix))
}

/// Prepend every matching payload to a workbench entry module.
pub fn Apply(Module:&str, Text:&str, Skip:bool, SkipUI:bool) -> Option<Effect> {
	if Skip {
		return None;
	}

	let Normalised = Module.replace('\\', "/");

	let Table = Entries();

	let Matching:Vec<&Entry> = Table
		.iter()
		.filter(|Entry| Targets(Entry, &Normalised))
		.filter(|Entry| !(Entry.UI && SkipUI))
		.collect();

	if Matching.is_empty() {
		return None;
	}

	let mut Prefix = String::new();

	for Entry in &Matching {
		if Text.contains(Entry.Marker) {
			continue;
		}

		Prefix.push_str(&format!(
			"\n/* {} */\n{}\n",
			Entry.Marker, Entry.Program
		));
	}

	match Prefix.is_empty() {
		true => Some(Effect::Satisfied),

		false => Some(Effect::Rewritten(format!("{Prefix}{Text}"))),
	}
}

/// One file whose shell rewrite refused, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
	/// The file the pass could not rewrite.
	pub Path:PathBuf,

	/// Why the rewrite refused.
	pub Reason:String,
}

/// What the stylesheet payload pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The sheets whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The sheets that already carried their marker.
	pub Unchanged:usize,

	/// The files whose shell rewrite refused, with the reason.
	pub Refused:Vec<Refusal>,
}

/// Append the stylesheet payloads to every owned sheet under `Root`, and apply
/// the webview shell patches to the owned `pre/index.html` file.
pub fn Files(Root:&Path, Skip:bool, SkipUI:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Report = Report::default();

	let mut Paths:Vec<PathBuf> = Vec::new();

	Collect(Root, &mut Paths);

	Paths.sort();

	for Path in Paths {
		let Module = Path.to_string_lossy().replace('\\', "/");

		// The webview shell is HTML, which the module pass never walks: apply
		// the iframe shell patches here (wire-level, so `DisableUIFixes` does
		// not gate them).
		if Module
			.ends_with("vs/workbench/contrib/webview/browser/pre/index.html")
		{
			if let Ok(Text) = std::fs::read_to_string(&Path) {
				let mut Next = Text.clone();

				let Product_Changed =
					match crate::Rewrite::Product::Apply(&Next) {
						Some(Each) => {
							Next = Each;

							true
						},

						None => false,
					};

				let mut Shell_Refused:Option<String> = None;

				let Shell = match crate::Rewrite::Webview::Apply(&Module, &Next)
				{
					Some(crate::Rewrite::Webview::Effect::Rewritten(Each)) => {
						Next = Each;

						true
					},

					Some(crate::Rewrite::Webview::Effect::Satisfied) => false,

					Some(crate::Rewrite::Webview::Effect::Refused(Reason)) => {
						Shell_Refused = Some(Reason);

						false
					},

					None => false,
				};

				let Refused_Here = Shell_Refused.is_some();

				if let Some(Reason) = Shell_Refused {
					Report.Refused.push(Refusal {
						Path:Path.clone(),

						Reason,
					});
				}

				if Product_Changed || Shell {
					if std::fs::write(&Path, Next).is_ok() {
						Report.Written.push(Path);
					}
				} else if !Refused_Here {
					Report.Unchanged += 1;
				}
			}

			continue;
		}

		if SkipUI {
			continue;
		}

		let Sheet = Sheet_Table.iter().find(|Sheet| (Sheet.Owns)(&Module));

		let Some(Sheet) = Sheet else {
			continue;
		};

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Live = Live_Dir();

		let Sheet_Content = Sheet_Text(Sheet, Live.as_deref());

		// The sheet carries its marker at its head inside a `/* ... */`
		// comment: a present marker means the previous sheet starts at that
		// comment and runs to the end of the file, so a changed live sheet
		// replaces that tail instead of being skipped.
		let Next = match Text.find(Sheet.Marker) {
			Some(At) => {
				let Start = match Text[..At].rfind("/*") {
					Some(Index) => Index,

					None => At,
				};

				format!("{}\n{}", Text[..Start].trim_end(), Sheet_Content)
			},

			None => format!("{}\n{}", Text.trim_end(), Sheet_Content),
		};

		if Next == Text {
			Report.Unchanged += 1;

			continue;
		}

		if std::fs::write(&Path, Next).is_ok() {
			Report.Written.push(Path);
		}
	}

	Report
}

/// Walk `Dir` collecting every `.css` and `.html` file.
fn Collect(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.is_dir() {
			Collect(&Path, Out);

			continue;
		}

		match Path.extension().and_then(|Each| Each.to_str()) {
			Some("css") | Some("html") => Out.push(Path),

			_ => {},
		}
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// `Apply` prepends every payload in order to a workbench entry and a
	/// second run is `Satisfied`.
	#[test]
	fn Apply_Prepends_All_Entry_Payload_Once() {
		let Module = "vs/code/browser/workbench/workbench.js";

		let Text = "export const workbench = 1;\n";

		let First = match Apply(Module, Text, false, false) {
			Some(Effect::Rewritten(Each)) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

		for Entry in Payload_Table.iter() {
			assert!(
				First.contains(Entry.Marker),
				"missing marker {}",
				Entry.Marker
			);
		}

		assert!(First.ends_with(Text));

		assert!(
			First.find(Payload_Table[0].Marker).unwrap()
				< First.find(Payload_Table[1].Marker).unwrap()
		);

		assert_eq!(
			Apply(Module, &First, false, false),
			Some(Effect::Satisfied)
		);
	}

	/// `Disable` skips every payload; `DisableUIFixes` skips only the UI ones.
	#[test]
	fn Gates_Skip_The_Right_Payload() {
		let Module = "vs/code/electron-browser/workbench/workbench.js";

		assert_eq!(Apply(Module, "x", true, false), None);

		let Text = match Apply(Module, "x", false, true) {
			Some(Effect::Rewritten(Each)) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

		assert!(Text.contains(Store::Vocabulary::Marker::Payload_WebView));

		assert!(!Text.contains(Store::Vocabulary::Marker::Payload_Lazy_Paint));

		assert!(!Text.contains(Store::Vocabulary::Marker::Payload_Eager_Idle));
	}

	/// A non-entry module is not owned.
	#[test]
	fn Other_Modules_Are_Not_Owned() {
		assert_eq!(
			Apply("vs/workbench/workbench.desktop.main.js", "x", false, false),
			None
		);
	}

	/// The stylesheet payloads append once to owned CSS files only.
	#[test]
	fn Files_Append_Owned_Sheets_Once() {
		let Root = std::env::temp_dir()
			.join(format!("rest-payload-files-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		let Editor = Root.join("vs/editor/browser/widget/editor.css");

		let Terminal = Root
			.join("vs/workbench/contrib/terminal/browser/media/terminal.css");

		let Other = Root.join("vs/workbench/browser/media/style.css");

		for Path in [&Editor, &Terminal, &Other] {
			std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

			std::fs::write(Path, ".a { color: red; }\n").unwrap();
		}

		let First = Files(&Root, false, false);

		assert_eq!(First.Written.len(), 2);

		assert_eq!(First.Unchanged, 0);

		assert!(
			std::fs::read_to_string(&Editor)
				.unwrap()
				.contains(Store::Vocabulary::Marker::Payload_Editor_GPU)
		);

		assert!(
			std::fs::read_to_string(&Terminal)
				.unwrap()
				.contains(Store::Vocabulary::Marker::Payload_Terminal_GPU)
		);

		assert!(
			!std::fs::read_to_string(&Other)
				.unwrap()
				.contains(Store::Vocabulary::Marker::Payload_Editor_GPU)
		);

		let Second = Files(&Root, false, false);

		assert_eq!(Second.Written.len(), 0);

		assert_eq!(Second.Unchanged, 2);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
