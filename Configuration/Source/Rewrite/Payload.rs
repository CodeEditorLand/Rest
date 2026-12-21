//! # Rewrite::Payload: the shell-reality payloads Rest prepends to the workbench
//!
//! ## Contract
//!
//! - `Entry`: one payload - its name, the module suffixes it targets, its
//!   build-time marker, the compiled program it prepends, and whether it is a
//!   UI/rendering payload (`UI`, skipped under `DisableUIFixes`).
//! - `Entries() -> &'static [Entry]`: the declared order the payloads prepend
//!   in. Entry payloads target both workbench entries
//!   (`vs/code/browser/workbench/workbench.js` and
//!   `vs/code/electron-browser/workbench/workbench.js`). The last four are the
//!   shell polyfill bundles (`Polyfill/Telemetry`, `Process`, `FileProtocol`,
//!   `IPCRenderer`) compiled by `Build.rs` `Polyfill()` from
//!   `Rewrite/Polyfill/*.ts`; they are wire-level (`UI` false) and skipped only
//!   by `Disable`.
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
//!   GPU-layer sheet.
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

use std::path::{Path, PathBuf};

use crate::Rewrite::Program::Effect;

/// One payload Rest prepends to a workbench entry module.
pub struct Entry {
	/// The payload name, as reported in refusals and diagnostics.
	pub Name:&'static str,

	/// The module suffixes this payload targets.
	pub Modules:&'static [&'static str],

	/// The build-time marker that proves the payload already landed.
	pub Marker:&'static str,

	/// The compiled program text prepended to the module.
	pub Program:&'static str,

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

/// Include one bundled shell polyfill from `OUT_DIR/Rewrite/Polyfill`.
macro_rules! Polyfill {
	($Path:literal) => {
		include_str!(concat!(
			env!("OUT_DIR"),
			"/Rewrite/Polyfill/",
			$Path,
			".js"
		))
	};
}

const Polyfill_Telemetry:&str = Polyfill!("Telemetry");

const Polyfill_File_Protocol:&str = Polyfill!("FileProtocol");

const Polyfill_IPC:&str = Polyfill!("IPCRenderer");

const Polyfill_Process:&str = Polyfill!("Process");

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

const Editor_GPU:&str = include_str!("Style/EditorGPULayer.css");

const Terminal_GPU:&str = include_str!("Style/TerminalGPULayer.css");

/// The payload table, in the order the programs prepend.
const Payload_Table:[Entry; 15] = [
	Entry {
		Name:"WebViewPolyfills",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_WebView,

		Program:WebView,

		UI:false,
	},
	Entry {
		Name:"DisableLazyPaint",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Lazy_Paint,

		Program:Lazy_Paint,

		UI:true,
	},
	Entry {
		Name:"WorkbenchInteractivity",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Interactivity,

		Program:Interactivity,

		UI:true,
	},
	Entry {
		Name:"WorkbenchPaintPrime",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Paint_Prime,

		Program:Paint_Prime,

		UI:true,
	},
	Entry {
		Name:"MacTitlebarOffset",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Mac_Titlebar,

		Program:Mac_Titlebar,

		UI:false,
	},
	Entry {
		Name:"PartZIndex",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Part_Z,

		Program:Part_Z,

		UI:true,
	},
	Entry {
		Name:"TelemetryConsentOff",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Telemetry_Off,

		Program:Telemetry_Off,

		UI:false,
	},
	Entry {
		Name:"StripBackgroundPolling",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polling,

		Program:Polling,

		UI:false,
	},
	Entry {
		Name:"EagerLifecyclePhase",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Eager_Lifecycle,

		Program:Eager_Lifecycle,

		UI:false,
	},
	Entry {
		Name:"EagerExtensionActivation",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Eager_Activation,

		Program:Eager_Activation,

		UI:false,
	},
	Entry {
		Name:"EagerIdleValue",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Eager_Idle,

		Program:Eager_Idle,

		UI:true,
	},
	Entry {
		Name:"PolyfillTelemetry",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_Telemetry,

		Program:Polyfill_Telemetry,

		UI:false,
	},
	Entry {
		Name:"PolyfillProcess",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_Process,

		Program:Polyfill_Process,

		UI:false,
	},
	Entry {
		Name:"PolyfillFileProtocol",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_File_Protocol,

		Program:Polyfill_File_Protocol,

		UI:false,
	},
	Entry {
		Name:"PolyfillIPCRenderer",

		Modules:Workbench_Entries,

		Marker:Store::Vocabulary::Marker::Payload_Polyfill_IPC,

		Program:Polyfill_IPC,

		UI:false,
	},
];

/// The payload table.
pub fn Entries() -> &'static [Entry] { &Payload_Table }

/// One stylesheet payload: the path predicate, the marker and the sheet text.
struct Sheet {
	/// Whether the module path is owned by this sheet.
	Owns:fn(&str) -> bool,

	/// The build-time marker that proves the sheet already landed.
	Marker:&'static str,

	/// The sheet text appended to the owned file.
	Text:&'static str,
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
		Owns:Editor_Owns,

		Marker:Store::Vocabulary::Marker::Payload_Editor_GPU,

		Text:Editor_GPU,
	},
	Sheet {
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

	let Matching:Vec<&Entry> = Payload_Table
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

/// What the stylesheet payload pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The sheets whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The sheets that already carried their marker.
	pub Unchanged:usize,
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

				let Shell = match crate::Rewrite::Webview::Apply(&Module, &Next)
				{
					Some(crate::Rewrite::Webview::Effect::Rewritten(Each)) => {
						Next = Each;

						true
					},

					Some(crate::Rewrite::Webview::Effect::Satisfied) => false,

					_ => false,
				};

				if Product_Changed || Shell {
					if std::fs::write(&Path, Next).is_ok() {
						Report.Written.push(Path);
					}
				} else {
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

		if Text.contains(Sheet.Marker) {
			Report.Unchanged += 1;

			continue;
		}

		let Next = format!("{}\n{}", Text.trim_end(), Sheet.Text);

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
