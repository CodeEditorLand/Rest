//! # Rewrite::Terminal: bypass Electron's MessagePort pty-host connection
//!
//! ## Contract
//!
//! - `Apply(Module, Text) -> Option<Effect>`: owns
//!   `workbench/contrib/terminal/electron-browser/localTerminalBackend.js`;
//!   replaces the whole `async _connectToDirectProxy()` method with the
//!   `_localPtyService` body from `TerminalBody.js` (mechanism: brace-matched
//!   span replace).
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

/// The one module this rewrite owns.
const Module_Suffix:&str =
	"workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

/// The replacement method text.
const Land_Body:&str = include_str!("TerminalBody.js");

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
	let Normalised = Module.replace('\\', "/");

	if !Normalised.ends_with(Module_Suffix) {
		return None;
	}

	if Text.contains(Marker) {
		return Some(Effect::Satisfied);
	}

	let Some(Start) = Text.find("async _connectToDirectProxy()") else {
		return Some(Effect::Refused(
			"the `async _connectToDirectProxy()` method was not found"
				.to_string(),
		));
	};

	let Some(Open_Rel) = Text[Start..].find('{') else {
		return Some(Effect::Refused(
			"the `_connectToDirectProxy` body opening brace was not found"
				.to_string(),
		));
	};

	let Open = Start + Open_Rel;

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

	let Some(End) = End else {
		return Some(Effect::Refused(
			"the `_connectToDirectProxy` body closing brace was not found"
				.to_string(),
		));
	};

	Some(Effect::Rewritten(format!(
		"{}{}{}",
		&Text[..Start],
		Land_Body.trim_end(),
		&Text[End..]
	)))
}

#[cfg(test)]
mod Test {
	use super::*;

	/// The method is replaced once and a second run is `Satisfied`.
	#[test]
	fn Method_Is_Replaced_Once() {
		let Module = "vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

		let Text = "class LocalTerminalBackend {\n\tasync _connectToDirectProxy() {\n\t\tawait acquirePort();\n\t}\n\tother() {}\n}\n";

		let Out = match Apply(Module, Text) {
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

	/// A missing method is refused; another module is not owned.
	#[test]
	fn Absent_Method_Is_Refused_And_Other_Modules_Are_Not_Owned() {
		let Module = "vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

		assert!(matches!(
			Apply(Module, "class A {}\n"),
			Some(Effect::Refused(_))
		));

		assert_eq!(Apply("vs/other.js", "x"), None);
	}
}
