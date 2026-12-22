//! # Rewrite::Terminal: bypass Electron's MessagePort pty-host connection
//!
//! ## Contract
//!
//! - `Apply(Module, Text) -> Option<Effect>`: owns
//!   `workbench/contrib/terminal/electron-browser/localTerminalBackend.js`;
//!   replaces the whole `async _connectToDirectProxy()` method with the method
//!   extracted from the compiled `Program/Terminal/Body.ts` program (mechanism:
//!   brace-matched span replace). The program is read from the live payload
//!   directory (`RestPayloadDir/Program/Terminal/Body.js`) when a watch session
//!   wrote it there, else the compile-time embedded copy (mechanism:
//!   `Live_Compiled`).
//! - `Effect::Rewritten` when the method was replaced, `Satisfied` when the
//!   `[Land] Bypass acquirePort` marker is already present, `Refused` when the
//!   method or its closing brace cannot be found, `None` for any other module.
//! - `MUST NOT` rewrite twice: the marker is the evidence (mechanism:
//!   `Text.contains`).
//!
//! ## Limits
//!
//! - The closing brace is found by naive brace depth, not a parser: a brace
//!   inside a string or comment in the method body would end the span early.
//! - Applies whenever the module is compiled; the module is only loaded by the
//!   Electron workbench route, so a non-Electron tree carries the patched file
//!   unused.
//!
//! Because: Tauri has no Electron utility process or
//! `vscode:createPtyHostMessageChannel` MessagePort; `acquirePort` never
//! resolves and every terminal call hangs unless the method routes through
//! `_localPtyService` instead.

/// The marker the patched method carries.
pub const Marker:&str = "[Land] Bypass acquirePort";

/// The method signature the rewrite looks for and splices.
const Signature:&str = "async _connectToDirectProxy()";

/// The one module this rewrite owns.
const Module_Suffix:&str =
	"workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

/// The tree-relative module this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Owned:&str =
	"vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

/// The embedded `Program/Terminal/Body.ts` program: a class wrapper around
/// the method so esbuild parses it; only the method text is spliced. Used as
/// the fallback when the live payload directory has no compiled copy.
const Land_Program_Embedded:&str =
	crate::Rewrite::Program::Program!("Terminal/Body");

/// What one terminal rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
	/// The module with the method replaced.
	Rewritten(String),

	/// The marker was already present.
	Satisfied,

	/// The anchor could not be found.
	Refused(String),
}

/// Replace `_connectToDirectProxy` with the `_localPtyService` body.
pub fn Apply(Module:&str, Text:&str) -> Option<Effect> {
	if !Module.replace('\\', "/").ends_with(Module_Suffix) {
		return None;
	}

	if Text.contains(Marker) {
		return Some(Effect::Satisfied);
	}

	let Some(Start) = Text.find(Signature) else {
		return Some(Effect::Refused(format!(
			"the `{Signature}` method was not found"
		)));
	};

	let Some(End) = Block_End(Text, Start) else {
		return Some(Effect::Refused(
			"the `_connectToDirectProxy` body closing brace was not found"
				.to_string(),
		));
	};

	Some(Effect::Rewritten(format!(
		"{}{}{}",
		&Text[..Start],
		(match Land_Body() {
			Some(Each) => Each,

			None => {
				return Some(Effect::Refused(format!(
					"the Terminal/Body program does not carry `{Signature}`"
				)));
			},
		})
		.trim_end(),
		&Text[End..]
	)))
}

/// The method text from the compiled `Terminal/Body` program, read live when a
/// watch session wrote it, else the embedded copy.
fn Land_Body() -> Option<String> {
	let Program = crate::Rewrite::Live_Compiled(
		"Program",
		"Terminal/Body",
		Land_Program_Embedded,
	);

	let Start = Program.find(Signature)?;

	let End = Block_End(&Program, Start)?;

	Some(Program[Start..End].to_string())
}

/// The exclusive end of the first braced block at or after `Start`.
fn Block_End(Text:&str, Start:usize) -> Option<usize> {
	let Open = Start + Text[Start..].find('{')?;

	let mut Depth = 0usize;

	let mut End = None;

	for (Offset, Char) in Text[Open..].char_indices() {
		match Char {
			'{' => Depth += 1,

			'}' => {
				Depth = Depth.saturating_sub(1);

				if Depth == 0 {
					End = Some(Open + Offset + 1);

					break;
				}
			},

			_ => {},
		}
	}

	End
}

#[cfg(test)]
mod Test {
	use super::*;

	/// The method is replaced once and a second run is `Satisfied`.
	#[test]
	fn Method_Is_Replaced_Once() {
		let Module = "vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

		let Out = match Apply(
			Module,
			"class LocalTerminalBackend {\n\tasync _connectToDirectProxy() {\n\t\tawait acquirePort();\n\t}\n\tother() {}\n}\n",
		) {
			Some(Effect::Rewritten(Each)) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

		assert!(Out.contains(Marker));

		assert!(Out.contains("_localPtyService"));

		assert!(Out.contains("other() {}"));

		assert_eq!(Apply(Module, &Out), Some(Effect::Satisfied));
	}

	/// The compiled program carries the method with its marker.
	#[test]
	fn Body_Comes_From_The_Compiled_Program() {
		let Body =
			Land_Body().expect("the compiled program carries the method");

		assert!(Body.starts_with(Signature));

		assert!(Body.contains(Marker));

		assert!(Body.contains("_localPtyService"));
	}

	/// A missing method is refused; another module is not owned.
	#[test]
	fn Absent_Method_Is_Refused_And_Other_Modules_Are_Not_Owned() {
		assert!(matches!(
			Apply(
				"vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js",
				"class A {}\n"
			),
			Some(Effect::Refused(_))
		));

		assert_eq!(Apply("vs/other.js", "x"), None);
	}
}
