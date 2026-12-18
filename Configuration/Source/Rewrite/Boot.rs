//! # Rewrite::Boot: the Electron workbench's error surfacing and boot marks
//!
//! ## What this is
//!
//! `Fn` prepends the two global error listeners to
//! `code/electron-browser/workbench/workbench.js`, marks the boot steps
//! (`resolveConfig`, `setupNLS`, `importModule`, `importDone`, `main`,
//! `mainDone`), backfills the init-data fields the workbench assumes are
//! non-null (`profiles` URIs, `colorScheme`, `detectedProfiles`,
//! `externalTerminal`, `perfMarks`, `backupPath`), and wraps
//! `result.main(configuration)` in a try/catch that reports through
//! `MountainIPCInvoke` (`diagnostic:log`, `lifecycle:advancePhase`).
//!
//! ## Why it exists
//!
//! The Sky build carried this as a post-build string-replace block over
//! `Static/Application/vs/.../workbench.js` - a tree Sky no longer copies, and
//! an anchor list whose variable names (`configuration2`, `result2`) no longer
//! match the emitted module. Here the rewrite runs inside the compile that owns
//! the module, the anchors are the emitted shapes, and a drifted anchor is a
//! refusal rather than a silent skip.
//!
//! ## What it refuses
//!
//! - An anchor that occurs zero times: `Absent(anchor)`.
//! - An anchor that occurs more than once: `Ambiguous(anchor, count)`.
//! - A second run: the marker (`land:wb:main`) short-circuits to
//!   `AlreadyPresent`.

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The listeners, backfill and marks were inserted.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// An anchor was not found.
	Absent(String),

	/// An anchor occurred more than once.
	Ambiguous(String, usize),
}

/// The boot marker; its presence means the rewrite already ran.
pub const Marker:&str = "land:wb:main";

/// The two global error listeners, prepended to the module.
const Listeners:&str = concat!(
	"window.addEventListener(\"unhandledrejection\",(e)=>{var r=e.reason;if(!r)return;var m=String(r.message||r);if(m.includes(\"Canceled\")||m.includes(\"FileNotFound\")||(r.code&&r.code===\"FileNotFound\")||m.includes(\"No such file or directory\")||m.includes(\"Script error\"))return;try{performance.mark(\"land:error:rejection:\"+m.slice(0,100))}catch{}});\n",
	"window.addEventListener(\"error\",(e)=>{if(!e.message||e.message===\"Script error.\")return;try{performance.mark(\"land:error:global:\"+e.message.slice(0,100))}catch{}});\n",
);

/// The init-data backfill, inserted before `setupNLS(configuration)`.
const Backfill:&str = concat!(
	"if(configuration.profiles){const _S=\"vscode-userdata\";const _fix=(p)=>{if(!p)return;if(!p.location)p.location={scheme:_S,path:\"/User/profiles/\"+(p.id||\"default\")};if(!p.promptsHome)p.promptsHome={scheme:_S,path:\"/User/prompts\"};if(!p.extensionsResource)p.extensionsResource={scheme:_S,path:\"/User/extensions.json\"};if(!p.mcpResource)p.mcpResource={scheme:_S,path:\"/User/mcp.json\"};};_fix(configuration.profiles.profile);if(Array.isArray(configuration.profiles.all))configuration.profiles.all.forEach(_fix);}",
	"if(!configuration.colorScheme)configuration.colorScheme={dark:false,highContrast:false};",
	"if(!Array.isArray(configuration.detectedProfiles))configuration.detectedProfiles=[];",
	"if(!configuration.externalTerminal)configuration.externalTerminal={windows:{},osx:{},linux:{}};",
	"if(!Array.isArray(configuration.perfMarks))configuration.perfMarks=[];",
	"if(typeof configuration.backupPath!==\"string\")configuration.backupPath=\"\";",
);

/// The `result.main` wrapper: marks, diagnostics and phase advances.
const Main:&str = concat!(
	"performance.mark(\"land:wb:main\");try{",
	"const _L=(tag,msg,...extras)=>{try{const I=globalThis.__TAURI__?.core?.invoke??globalThis.__TAURI__?.invoke;if(typeof I===\"function\")I(\"MountainIPCInvoke\",{method:\"diagnostic:log\",params:[tag,msg,...extras]});}catch{}};",
	"const _A=(phase)=>{try{const I=globalThis.__TAURI__?.core?.invoke??globalThis.__TAURI__?.invoke;if(typeof I===\"function\")I(\"MountainIPCInvoke\",{method:\"lifecycle:advancePhase\",params:[phase]}).catch(()=>{performance.mark(\"land:wb:phase:\"+phase+\":error\");});performance.mark(\"land:wb:phase:\"+phase+\":sent\");}catch{performance.mark(\"land:wb:phase:\"+phase+\":threw\");}};",
	"_L(\"wb:boot\",\"pre-main href=\"+location.href+\" search=\"+location.search,{folderUri:configuration?.folderUri??null,workspace:configuration?.workspace??null,windowId:configuration?.windowId??null});",
	"_A(3);",
	"await result.main(configuration);",
	"performance.mark(\"land:wb:mainDone\");",
	"_L(\"wb:boot\",\"post-main completed\",\"reloadCount=\"+(performance.getEntriesByType?performance.getEntriesByType(\"navigation\")?.length??-1:-1));",
	"setTimeout(()=>_A(4),1500);",
	"}catch(_e){performance.mark(\"land:wb:mainError\");",
	"try{const I=globalThis.__TAURI__?.core?.invoke??globalThis.__TAURI__?.invoke;if(typeof I===\"function\")I(\"MountainIPCInvoke\",{method:\"diagnostic:log\",params:[\"wb:boot\",\"main-threw\",String(_e?.message||_e),String(_e?.stack||\"\").slice(0,400)]});}catch{}}",
);

/// The emitted anchors, in the order they are checked.
const Anchors:[&str; 4] = [
	"const configuration = await resolveWindowConfiguration();",
	"setupNLS(configuration);",
	"const result = await import(workbenchUrl);",
	"result.main(configuration);",
];

/// Insert the listeners, backfill and boot marks into one module.
pub fn Fn(Text:&str) -> Outcome {
	match Text.contains(Marker) {
		true => {
			return Outcome::AlreadyPresent;
		},

		false => {},
	}

	for Anchor in Anchors {
		let Count = Text.matches(Anchor).count();

		match Count {
			0 => {
				return Outcome::Absent(Anchor.to_string());
			},

			1 => {},

			More => {
				return Outcome::Ambiguous(Anchor.to_string(), More);
			},
		}
	}

	let mut Out = format!("{Listeners}{Text}");

	Out = Out.replacen(
		Anchors[0],
		&format!("performance.mark(\"land:wb:resolveConfig\");{}", Anchors[0]),
		1,
	);

	Out = Out.replacen(
		Anchors[1],
		&format!(
			"{Backfill}performance.mark(\"land:wb:setupNLS\");{}",
			Anchors[1]
		),
		1,
	);

	Out = Out.replacen(
		Anchors[2],
		&format!(
			"performance.mark(\"land:wb:importModule\");{}performance.mark(\"land:wb:importDone\");",
			Anchors[2]
		),
		1,
	);

	Out = Out.replacen(Anchors[3], Main, 1);

	Outcome::Rewritten(Out)
}
