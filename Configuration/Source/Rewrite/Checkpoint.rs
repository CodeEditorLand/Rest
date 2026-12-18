//! # Rewrite::Checkpoint: the desktop main's boot marks
//!
//! ## What this is
//!
//! `Fn` inserts the six `performance.mark` checkpoints into
//! `workbench/electron-browser/desktop.main.js` by replacing each anchor
//! (taken from the emitted bytes) with an IIFE wrapper around it, and refuses
//! when an anchor occurs zero or more than one times. The first mark is the
//! marker: a module that already carries it is `AlreadyPresent`.
//!
//! ## Why it exists
//!
//! The Sky build carried these six patches as a post-build string-replace list
//! against `Static/Application/vs/.../desktop.main.js` - a tree Sky no longer
//! copies, and an anchor list one of whose entries no longer matches the
//! emitted module. Here the rewrite runs inside the compile that owns the
//! module, the anchors are the emitted shapes, and a drifted anchor is a
//! refusal rather than a silent skip.
//!
//! ## What it refuses
//!
//! - An anchor that occurs zero times: `Absent(anchor)`.
//! - An anchor that occurs more than once: `Ambiguous(anchor, count)`.
//! - A second run: the marker short-circuits to `AlreadyPresent`.

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The marks were inserted.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// An anchor was not found.
	Absent(String),

	/// An anchor occurred more than once.
	Ambiguous(String, usize),
}

/// The first mark, used as the idempotence marker.
pub const Marker:&str = "land:desktop:CP1:MainProcessService";

/// The anchors and the marks they wrap, as the emitted module prints them.
const Marks:[(&str, &str); 6] = [
	(
		"new ElectronIPCMainProcessService(this.configuration.windowId)",
		"(()=>{performance.mark(\"land:desktop:CP1:MainProcessService\");return new ElectronIPCMainProcessService(this.configuration.windowId)})()",
	),
	(
		"new NativeWorkbenchEnvironmentService(this.configuration, productService)",
		"(()=>{performance.mark(\"land:desktop:CP2:EnvironmentService\");return new NativeWorkbenchEnvironmentService(this.configuration, productService)})()",
	),
	(
		"new SharedProcessService(this.configuration.windowId, logService)",
		"(()=>{performance.mark(\"land:desktop:CP3:SharedProcessService\");return new SharedProcessService(this.configuration.windowId, logService)})()",
	),
	(
		"new FileService(logService)",
		"(()=>{performance.mark(\"land:desktop:CP4:FileService\");return new FileService(logService)})()",
	),
	(
		"const [{ configurationService, agentsModeService }, storageService] = await Promise.all([",
		"performance.mark(\"land:desktop:CP5:PromiseAll\");const [{ configurationService, agentsModeService }, storageService] = await Promise.all([",
	),
	(
		"const workbench = new Workbench(",
		"performance.mark(\"land:desktop:CP6:Workbench\");const workbench = new Workbench(",
	),
];

/// Insert the boot marks into one module.
pub fn Fn(Text:&str) -> Outcome {
	match Text.contains(Marker) {
		true => {
			return Outcome::AlreadyPresent;
		},

		false => {},
	}

	for (Anchor, _) in Marks {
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

	let mut Out = Text.to_string();

	for (Anchor, Wrapped) in Marks {
		Out = Out.replacen(Anchor, Wrapped, 1);
	}

	Outcome::Rewritten(Out)
}
