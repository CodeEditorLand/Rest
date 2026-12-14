//! # Server: compile the VS Code server tree, then place what it runs with
//!
//! ## What this is
//!
//! One verb that owns the whole server product: the compile of the dependency's
//! TypeScript into `out/`, and the placements the server needs beside it -
//! extensions, the product and package descriptors, and the entry that sets
//! `globalThis._VSCODE_FILE_ROOT`.
//!
//! ## Why it exists
//!
//! The same facts used to be spread across a shell script, a JSON config and a
//! set of CLI flags: the input root here, the output root there, the exclusion
//! list in a quoted argument, the placements in a document parsed back in. A
//! mutation keeps them together, so the paths a server build requires are
//! readable in one place, checked by the compiler, and cannot drift from each
//! other - the layout is a fact about this product, not about the build that
//! happens to invoke it.
//!
//! The layout is upstream's `resources/app`: the code lives in `out/`, so
//! `_VSCODE_FILE_ROOT` is `<root>/out`, and `extensions/`, `product.json` and
//! `package.json` sit beside it - which is where the server's
//! `/oss-dev/static/out/` mount and its `../extensions` scan both look.
//!
//! ## What it refuses
//!
//! - A compile that does not fail the run: the placements are not attempted
//!   when the compile errors.
//! - A second layout: `Dependency` and `Root` are the only paths here, and
//!   `Artifact::Server` derives its destinations from the same `Root`.
//!
//! ## Schema index
//!
//! `Server` declares the operation and its two relations, the compile and the
//! placement.

use crate::{Artifact, Compiler, Configuration::Compile::Struct as Compile};

/// The dependency the server is built from, relative to the build's working
/// directory (`Element/Output`).
const Dependency:&str = "../../Dependency/Microsoft/Dependency/Editor";

/// The tree the node server runs from.
const Root:&str = "Target/Microsoft/VSCode";

/// The fragments the compile skips.
///
/// `/test/` rather than `test`: the matcher is a substring of the full path, so
/// a bare `test` would also swallow `latest/`. The test corpus is half of the
/// code tree - 100 MB of 210 - and none of it belongs in a served product.
const Exclude:&[&str] = &["node_modules", ".d.ts", "/test/"];

/// Compile the server, then realise the tree it runs with.
pub async fn Fn() -> anyhow::Result<()> {
	let Options = Compile {
		Entry: vec![vec![format!("{}/src", Dependency)]],

		Separator: std::path::MAIN_SEPARATOR,

		Pattern: ".ts".to_string(),

		Exclude: Exclude.iter().map(|Each| Each.to_string()).collect(),

		Config: Default::default(),

		Output: format!("{}/out", Root),

		// VS Code compatibility: false keeps the assignment form for class
		// fields.
		UseDefineForClassFields: false,
	};

	Compiler::Run::Fn(Options, true).await?;

	Artifact::Server::Fn()
}
