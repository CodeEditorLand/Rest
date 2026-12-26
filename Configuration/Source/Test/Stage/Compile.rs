//! # Test::Stage::Compile: compile one upstream test root in place beside the product tree
//!
//! ## Contract
//!
//! - `Fn(<Input>, <Output>, <Exclude>, <Config>) -> anyhow::Result<(usize,
//!   usize)>`: walks `<Input>` for `.ts` files (skipping `.d.ts` and any path
//!   whose slash-normalised full path contains a non-empty `<Exclude>`
//!   fragment), compiles each with `Compiler::Struct::Compile` under the
//!   product `<Config>` to `<Output>/<relative path>.js`, then runs
//!   `Server::Carry::Fn(<Input>, <Output>, <Exclude>)` for non-code fixtures;
//!   returns `(compiled, carried)`.
//! - `MUST NOT` rebase relative specifiers: the output mirrors the input's
//!   position in the `vs` tree (`out/vs/<root>`), so `../../common/strings.js`
//!   in a test must keep resolving to the compiled product module at
//!   `out/vs/base/common/strings.js`. The lifecycle walker
//!   (`Compiler::Lifecycle::Run::One`) rewrites specifiers that escape its root
//!   for a relocated output; a test root is not relocated, so this leaf calls
//!   `Compiler::Struct::Compile` directly with the source text (mechanism:
//!   `Compiler.Compile(&Text, Source, &Destination)` without the lifecycle
//!   rebase).
//! - `MUST` reuse the product compiler configuration so test modules are
//!   emitted with the same target/module format as the product tree (mechanism:
//!   `Config.clone()` from `Profile.Config`).
//! - Refuses a read, compile or carry error as `Err` naming the file
//!   (mechanism: `anyhow::Result` and `?`).
//!
//! ## Limits
//!
//! - Sequential (one file at a time): the first batch is ~86 files; a full
//!   corpus stage can add a worker pool here without changing the contract.
//! - Writes only `.js` (and `.map` when the product config enables source maps)
//!   for `.ts` files; does not clean files already under `<Output>`.
//! - `.d.ts` files and excluded fragments are skipped, matching the product
//!   walk. Symlinks are not followed (`WalkDir` default).
//!
//! Because: upstream tests import product modules through relative paths
//! (`../../common/strings.js`); compiling them into `out/vs/<root>` must keep
//! those specifiers intact so they resolve to the compiled product tree.

use crate::{Compiler, Configuration, Server};

/// Compiles one test root in place and carries its fixtures; returns
/// `(compiled, carried)`.
pub fn Fn(
	Input:&str,

	Output:&str,

	Exclude:&[&str],

	Config:&Configuration::Request::Compiler::Struct,
) -> anyhow::Result<(usize, usize)> {

	let Compiler = Compiler::Struct::Fn(Config.clone());

	let mut Compiled = 0usize;

	for Each in walkdir::WalkDir::new(Input) {
		let Ok(Entry) = Each else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Text = Path.to_string_lossy();

		let Normalised = Text.replace('\\', "/");

		if Exclude.iter().any(|Fragment| {
			!Fragment.is_empty() && Normalised.contains(Fragment)
		}) {
			continue;
		}

		if !Normalised.ends_with(".ts") || Text.ends_with(".d.ts") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(Input) else {
			continue;
		};

		let Destination =
			std::path::Path::new(Output).join(Relative).with_extension("js");

		if let Some(Parent) = Destination.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		let Source = std::fs::read_to_string(Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test compile: cannot read {}: {Cause}",

				Path.display()
			)
		})?;

		Compiler.Compile(&Text, Source, &Destination).map_err(|Cause| {
			anyhow::anyhow!("test compile: {}: {Cause}", Path.display())
		})?;

		Compiled += 1;
	}

	let Carried = Server::Carry::Fn(Input, Output, Exclude)?;

	Ok((Compiled, Carried))
}
