//! # Test::Stage::Manifest: inventory the staged upstream test modules
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Source>, <Roots>, <Harness>) -> anyhow::Result<usize>`: walks
//!   each `<Source>/<root>` for `*.test.ts` files (skipping `node_modules`
//!   and `.d.ts`), derives module ids `<root>/<relative path without .ts>`
//!   (for example `vs/base/test/common/strings.test`), assigns each a layer
//!   through `Layer::Fn`, and writes `<Out>/vs/land-test/manifest.json` as
//!   pretty JSON:
//!   `{schema:1, generator:"Rest Test::Stage", roots:[...], harness:[...],
//!   modules:[{module, layer, kind:"test"}]}`. Returns the module count.
//! - `MUST` sort each root's walk by file name so the manifest is
//!   deterministic across runs and hosts (mechanism:
//!   `WalkDir::sort_by_file_name`).
//! - Refuses a missing root directory or a manifest write failure as `Err`.
//!
//! ## Limits
//!
//! - Lists test modules only; helper modules such as `utils.ts` are compiled
//!   into the tree but are not runnable manifest entries.
//! - A root's tests that the compile excluded (`node_modules`, `.d.ts`) are
//!   excluded here too; any other `.test.ts` file is listed even if its
//!   module later fails to import in the browser.
//!
//! Because: the bridge's `inventory()` and the driver read one list of what
//! was actually staged, written by the same stage that compiled it.

/// Writes `vs/land-test/manifest.json` and returns the module count.
pub fn Fn(
	Out:&str,
	Source:&str,
	Roots:&[String],
	Harness:&[&str],
) -> anyhow::Result<usize> {
	let mut Modules:Vec<serde_json::Value> = Vec::new();

	for Root in Roots {
		let Dir = std::path::Path::new(Source).join(Root);

		if !Dir.is_dir() {
			return Err(anyhow::anyhow!(
				"LandTestRoots: root `{Root}` does not exist at {}",
				Dir.display()
			));
		}

		for Each in walkdir::WalkDir::new(&Dir).sort_by_file_name() {
			let Ok(Entry) = Each else {
				continue;
			};

			if !Entry.file_type().is_file() {
				continue;
			}

			let Ok(Relative) = Entry.path().strip_prefix(&Dir) else {
				continue;
			};

			let Text = Relative.to_string_lossy().replace('\\', "/");

			if !Text.ends_with(".test.ts")
				|| Text.ends_with(".d.ts")
				|| Text.contains("node_modules")
			{
				continue;
			}

			let Module = format!("{Root}/{}", Text.trim_end_matches(".ts"));

			let Layer = crate::Test::Stage::Layer::Fn(&Module);

			Modules.push(serde_json::json!({
				"module": Module,
				"layer": Layer,
				"kind": "test",
			}));
		}
	}

	let Count = Modules.len();

	let Manifest = serde_json::json!({
		"schema": 1,
		"generator": "Rest Test::Stage",
		"roots": Roots,
		"harness": Harness,
		"modules": Modules,
	});

	let Dir = std::path::Path::new(Out).join("vs/land-test");

	std::fs::create_dir_all(&Dir)?;

	std::fs::write(
		Dir.join("manifest.json"),
		format!("{}\n", serde_json::to_string_pretty(&Manifest)?),
	)?;

	Ok(Count)
}
