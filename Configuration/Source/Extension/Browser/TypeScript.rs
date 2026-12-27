//! # Extension::Browser::TypeScript: the TypeScript web tsserver worker and libs
//!
//! ## Contract
//!
//! - `Fn(Base:&Path) -> Result<usize>`: when
//!   `<Base>/typescript-language-features/web/src/webServer.ts` exists, bundles
//!   it directly from TypeScript source (Rolldown's OXC transform, no
//!   `tsc`/esbuild step) into
//!   `typescript-language-features/dist/browser/typescript/tsserver.web.js` and
//!   copies the TypeScript compiler data the worker reads beside it: every
//!   `lib.*.d.ts` and `typesMap.json` from
//!   `<Base>/node_modules/typescript/lib`, plus each locale directory that
//!   carries `diagnosticMessages.generated.json`.
//! - The worker bundle mirrors upstream's `esbuild.browser.mts`: browser
//!   platform, browser `process.*` defines, `path`/runtime aliases from
//!   `Find_Aliases`, `.wasm` as a data URL, `perf_hooks` external (the
//!   TypeScript package maps it to an empty module through its `browser` field;
//!   the guarded Node-only `require("perf_hooks")` is never reached in a
//!   worker), and an IIFE format because the client constructs the worker with
//!   `new Worker(path)` (classic script, not `type: "module"`).
//! - Copies are write-if-changed: an unchanged lib tree is not rewritten on the
//!   next compile run, while the worker bundle itself is regenerated like every
//!   other browser bundle.
//! - Refuses a Rolldown failure, a missing output file or a missing
//!   `path-browserify` as an error instead of leaving the worker absent.
//!
//! ## Limits
//!
//! - Only the web tsserver worker and its compiler data are produced; the Node
//!   tsserver (`out/tsserver.js`) stays with the per-file extension compile and
//!   the browser client entry stays with the declared browser bundle.
//! - The lib copy is the whole `lib/` set the installed compiler ships, not a
//!   hand-maintained subset, so a TypeScript version bump needs no edit here.
//! - The bundle is unminified/un-tree-shaken, consistent with the other browser
//!   bundles; it embeds the installed `typescript.js` compiler (about 9 MB
//!   before bundling).
//!
//! Because: upstream's `esbuild.browser.mts` emits this worker from the same
//! TypeScript source; Rest already ships Rolldown with OXC's TypeScript
//! transform, so the worker can be compiled and bundled at build time from
//! the pinned compiler instead of being loaded/inferred at runtime.

use std::path::Path;

use anyhow::{Result, anyhow};

use super::{Bundle_With, Find_Aliases};

/// Emit the TypeScript web tsserver worker and its compiler data under `Base`.
///
/// Returns `1` when the worker bundle was written (matching the other browser
/// worker counts), `0` when the extension or its web source is absent.
pub(super) async fn Fn(Base:&Path) -> Result<usize> {
	let Directory = Base.join("typescript-language-features");

	let Entry = Directory.join("web/src/webServer.ts");

	if !Entry.is_file() {
		return Ok(0);
	}

	let Destination = Directory.join("dist/browser/typescript/tsserver.web.js");

	let Aliases = Find_Aliases(&Directory)?;

	// `Bundle_With` makes the destination's parent; the lib copy below uses
	// the same directory.
	Bundle_With(
		&Directory,
		&Entry,
		&Destination,
		Some(rolldown::OutputFormat::Iife),
		&Aliases,
		&[],
		false,
		&["perf_hooks"],
	)
	.await?;

	println!(
		"extensions\tbrowser worker typescript-language-features: \
		 web/src/webServer.ts -> dist/browser/typescript/tsserver.web.js"
	);

	let Libs = Copy_Libs(Base, &Directory)?;

	if Libs > 0 {
		println!(
			"extensions\tbrowser assets typescript-language-features: \
			 {Libs} file(s) -> dist/browser/typescript/"
		);
	}

	Ok(1)
}

/// Copy the TypeScript compiler data the web worker reads at runtime into
/// `dist/browser/typescript/`: all `*.d.ts` lib files, `typesMap.json` and
/// each locale directory's diagnostic messages. Returns how many files were
/// written (unchanged files are skipped).
fn Copy_Libs(Base:&Path, Directory:&Path) -> Result<usize> {
	let Libs = Base.join("node_modules/typescript/lib");

	if !Libs.is_dir() {
		return Ok(0);
	}

	let Destination = Directory.join("dist/browser/typescript");

	std::fs::create_dir_all(&Destination).map_err(|Cause| {
		anyhow!("create {}: {Cause}", Destination.display())
	})?;

	let mut Written = 0usize;

	for Each in std::fs::read_dir(&Libs)? {
		let Path = Each?.path();

		if !Path.is_file() {
			continue;
		}

		let Some(Name) = Path.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if !(Name.ends_with(".d.ts") || Name == "typesMap.json") {
			continue;
		}

		if Copy_If_Changed(&Path, &Destination.join(Name))? {
			Written += 1;
		}
	}

	// Locale packs: `validateLocaleAndSetLanguage` reads
	// `<locale>/diagnosticMessages.generated.json`; copy every directory that
	// carries one instead of hard-coding upstream's language list.
	for Each in std::fs::read_dir(&Libs)? {
		let Lang = Each?.path();

		if !Lang.is_dir()
			|| !Lang.join("diagnosticMessages.generated.json").is_file()
		{
			continue;
		}

		let Some(Name) = Lang.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		let Target = Destination.join(Name);

		std::fs::create_dir_all(&Target)
			.map_err(|Cause| anyhow!("create {}: {Cause}", Target.display()))?;

		for File in std::fs::read_dir(&Lang)? {
			let Source = File?.path();

			if !Source.is_file() {
				continue;
			}

			let Some(File_Name) =
				Source.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			if Copy_If_Changed(&Source, &Target.join(File_Name))? {
				Written += 1;
			}
		}
	}

	Ok(Written)
}

/// Copy `Source` to `Destination` only when the bytes differ (or the
/// destination is absent), creating the destination's parent first.
fn Copy_If_Changed(Source:&Path, Destination:&Path) -> Result<bool> {
	let Bytes = std::fs::read(Source)
		.map_err(|Cause| anyhow!("read {}: {Cause}", Source.display()))?;

	if std::fs::read(Destination).map(|Old| Old == Bytes).unwrap_or(false) {
		return Ok(false);
	}

	if let Some(Parent) = Destination.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Cause| anyhow!("create {}: {Cause}", Parent.display()))?;
	}

	std::fs::write(Destination, &Bytes)
		.map_err(|Cause| anyhow!("write {}: {Cause}", Destination.display()))?;

	Ok(true)
}
