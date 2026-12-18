//! # Rewrite: the text rewrites that keep upstream modules resolving under Land
//!
//! ## What this is
//!
//! Four shape-checked rewrites of compiled upstream modules, each its own
//! module: `Loader` (the workbench loader's base URL), `Worker` (every
//! worker-entry URL), `Icon` (the stylesheet and file-icon URL chains) and
//! `OutputFolder` (the lazy output-folder rejection). Shared here: `Outcome`,
//! and the deployment facts `Placement`/`Witness` the rewrites read.
//!
//! ## Why it exists
//!
//! Upstream resolves its resources through `vscode-file://vscode-app/` and a
//! loader base URL built from the module's own location; Land serves them from
//! an origin under `/Static/Application/`. `Loader` and `Worker` find their
//! constructions by AST shape; `Icon` and `OutputFolder` anchor on the exact
//! emitted text (`Insert::Fn`) - each records `Absent` rather than a silent
//! miss.
//!
//! ## What it refuses
//!
//! - A construction that is absent: `Absent`, so the caller can refuse the
//!   build rather than ship a module that resolves nowhere.
//! - A second rewrite: each family's marker is the evidence.
//! - A repeated placement: `Placement` is one value, and `Witness` is the one
//!   product that realises it.
//!
//! ## Schema index
//!
//! `Rewrite` declares the shared outcome and placement and four children:
//! `Loader`, `Worker`, `Icon`, `OutputFolder`.

pub mod Boot;

pub mod Checkpoint;

pub mod Enablement;

pub mod Icon;

pub mod Loader;

pub mod OutputFolder;

pub mod Worker;

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module with the rewrite applied.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The construction was not found.
	Absent,
}

/// Where the realized product puts its resources, and under which schemes.
///
/// These are deployment facts, not compiler facts. They were previously
/// repeated inside three separate functions, so a change of layout had to be
/// found in each of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
	/// Where application resources are served from.
	pub Application:&'static str,

	/// Where extension resources are served from.
	pub Extension:&'static str,

	/// The scheme upstream uses for its own resources.
	pub Scheme:&'static str,

	/// The host file-URI representation.
	pub FileScheme:&'static str,
}

/// The placement this product currently realises.
pub fn Witness() -> Placement {
	Placement {
		Application:"/Static/Application/",

		Extension:"/Extension/",

		Scheme:"vscode-file://vscode-app/",

		FileScheme:"file:///",
	}
}
