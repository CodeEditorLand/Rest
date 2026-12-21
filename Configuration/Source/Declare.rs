//! # Declare: type declarations for the compiled tree's public modules
//!
//! ## Contract
//!
//! - `Fn(Out, Source) -> Result<usize, String>`: emits the `.d.ts` closure of
//!   the pinned modules Wind imports from the compiled tree
//!   (`vs/base/common/uri.ts`, `vs/base/common/buffer.ts`,
//!   `vs/base/parts/ipc/common/ipc.net.ts`, `vs/base/parts/ipc/common/ipc.ts`)
//!   into `<Out>/vs/` with `tsrs` (`--declaration --emitDeclarationOnly
//!   --noCheck --rootDir <Source>/vs --outDir <Out>/vs`), so consumers that
//!   import `@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/...` through
//!   the pnpm link resolve the declaration beside the compiled module.
//!   Returns the number of `.d.ts` files written.
//! - `MUST` run `tsrs` in-process (mechanism: `tsrs_execute::execute::
//!   command_line`), the same compiler `Water::Typecheck` uses.
//! - Refuses a missing pinned `uri.ts`, a non-Success exit status, or an
//!   empty emission (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Emits only the `uri.ts` closure; the rest of `out` stays JS-only.
//! - The pinned source must exist at `<Source>/vs/base/common/uri.ts`.

use std::path::{Path, PathBuf};

use tsrs_core::context::Context;
use tsrs_execute::{execute, sys, tsc, tsc::ExitStatus};

/// The pinned modules whose declarations consumers resolve beside the compiled
/// modules (each entry is repo-relative under `vs/`).
const Modules:&[&str] = &[
	"base/common/uri.ts",
	"base/common/buffer.ts",
	"base/parts/ipc/common/ipc.net.ts",
	"base/parts/ipc/common/ipc.ts",
];

/// Emit the declaration closure of the public modules into `Out/vs`.
pub fn Fn(Out:&Path, Source:&Path) -> Result<usize, String> {
	let Root = Source.join("vs");

	let mut Inputs:Vec<String> = Vec::new();

	for Each in Modules {
		let File = Root.join(Each);

		if !File.is_file() {
			return Err(format!("Declare_Missing:{}", File.display()));
		}

		Inputs.push(File.to_string_lossy().to_string());
	}

	let System:&'static sys::OsSys = Box::leak(Box::new(sys::new_system()));

	let (Ctx, _Cancel) = Context::background().with_cancel();

	let mut Args:Vec<String> = vec![
		"--ignoreConfig".to_string(),
		"--noCheck".to_string(),
		"--declaration".to_string(),
		"--emitDeclarationOnly".to_string(),
		"--target".to_string(),
		"esnext".to_string(),
		"--module".to_string(),
		"esnext".to_string(),
		"--moduleResolution".to_string(),
		"bundler".to_string(),
		"--skipLibCheck".to_string(),
		"--rootDir".to_string(),
		Root.to_string_lossy().to_string(),
		"--outDir".to_string(),
		Out.join("vs").to_string_lossy().to_string(),
	];

	Args.extend(Inputs);

	let Result = execute::command_line(&Ctx, System, Args);

	tsc::System::flush(System);

	if Result.status != ExitStatus::Success {
		return Err(format!("Declare_Failed:{:?}", Result.status));
	}

	let Count = Count_Dts(&Out.join("vs"));

	if Count == 0 {
		return Err(format!(
			"Declare_Empty:{}",
			Out.join("vs").display()
		));
	}

	Ok(Count)
}

/// Count the `.d.ts` files below a directory.
fn Count_Dts(Root:&Path) -> usize {
	let mut Total = 0usize;

	let mut Stack:Vec<PathBuf> = vec![Root.to_path_buf()];

	while let Some(Dir) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Each in Entries.flatten() {
			let Path = Each.path();

			if Path.is_dir() {
				Stack.push(Path);
			} else if Path
				.file_name()
				.and_then(|Each| Each.to_str())
				.map(|Each| Each.ends_with(".d.ts"))
				.unwrap_or(false)
			{
				Total += 1;
			}
		}
	}

	Total
}
