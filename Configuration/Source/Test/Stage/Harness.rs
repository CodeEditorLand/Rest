//! # Test::Stage::Harness: stage the `vs/land-test` harness into the tree
//!
//! ## Contract
//!
//! - `Files`: the harness files staged into `<Out>/vs/land-test/` -
//!   `harness.html`, `runner.js`, `bridge.js`, `assert.js` and the minimal
//!   browser vendor assets (Mocha, Sinon, Sinon-test, xterm, iconv-lite and
//!   jschardet). The browser runner imports these through the harness import
//!   map; none is a product asset.
//! - `Source() -> PathBuf`: the harness source directory - `LandTestHarness`
//!   when set and non-blank, otherwise
//!   `<CARGO_MANIFEST_DIR>/../Sky/Source/Workbench/TestHarness`.
//! - `Fn(<Out>) -> anyhow::Result<usize>`: copies every `Files` entry from the
//!   source directory into `<Out>/vs/land-test/` byte-for-byte and returns the
//!   count. Every copy goes through `Hosted::File::Writes::Copy::Fn`, which creates the
//!   destination parent directory.
//! - Refuses a missing harness directory or a missing file as `Err` naming the
//!   path (mechanism: `anyhow::anyhow!`).
//!
//! ## Limits
//!
//! - Copies the fixed `Files` list only; a README or test fixture placed in the
//!   harness source directory is not staged.
//! - The default source path is resolved from the Rest crate root at compile
//!   time, so a relocated Rest binary needs `LandTestHarness` to point at the
//!   harness source directory.
//! - Does not validate the harness content; `runner.js` and `bridge.js` are
//!   syntax-checked by the harness tests, not here.
//! - Records one `Rest.Asset.Harness` `Hosted::Stage` row around the copy batch
//!   with wall, CPU and peak working set for the Asset workload; telemetry is
//!   best-effort observation and never changes the count or error.
//!
//! Because: the harness is source in Sky (not a product asset), and staging
//! it from the Rest stage keeps production packages free of it unless
//! `LandTestMode` is on.

use std::path::{Path, PathBuf};

/// The harness files staged into `<Out>/vs/land-test/`.
pub const Files: &[&str] = &[
	"harness.html",
	"runner.js",
	"bridge.js",
	"assert.js",
	"vendor/mocha.js",
	"vendor/mocha.css",
	"vendor/sinon-esm.js",
	"vendor/sinon-test-es.js",
	"vendor/xterm.mjs",
	"vendor/iconv-lite-umd.js",
	"vendor/jschardet.min.js",
];

/// The directory the harness files are copied from.
pub fn Source() -> PathBuf {
	match Hosted::Environment::Read::String("LandTestHarness")
		.ok()
		.filter(|Each| !Each.trim().is_empty())
	{
		Some(Dir) => PathBuf::from(Dir),

		None => {
			Path::new(env!("CARGO_MANIFEST_DIR"))
				.join("../Sky/Source/Workbench/TestHarness")
		},
	}
}

/// Stages the harness files into `<Out>/vs/land-test/`; returns the count.
pub fn Fn(Out: &str) -> anyhow::Result<usize> {
	let (Outcome, Measured) = Hosted::Stage::Measure(|| Fn_Inner(Out));

	let Detail = match &Outcome {
		Ok(Count) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(*Count > 0)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Asset.Harness",
		"Element/Rest/Configuration/Source/Test/Stage/Harness.rs",
		Measured,
		Detail,
	));

	Outcome
}

fn Fn_Inner(Out: &str) -> anyhow::Result<usize> {
	let From = Source();

	if !From.is_dir() {
		return Err(anyhow::anyhow!(
			"test harness source missing at {} (expected \
			 Sky/Source/Workbench/TestHarness; override with LandTestHarness)",
			From.display()
		));
	}

	let To = Path::new(Out).join("vs/land-test");

	Hosted::File::Writes::Ensure::Fn(&To)
		.map_err(|Cause| anyhow::anyhow!("test harness: {Cause}"))?;

	let mut Count = 0usize;

	for Name in Files {
		let Source = From.join(Name);

		Hosted::File::Writes::Copy::Fn(&Source, &To.join(Name)).map_err(|Cause| {
			anyhow::anyhow!(
				"test harness file missing or unreadable: {}: {Cause}",
				Source.display()
			)
		})?;

		Count += 1;
	}

	Ok(Count)
}
