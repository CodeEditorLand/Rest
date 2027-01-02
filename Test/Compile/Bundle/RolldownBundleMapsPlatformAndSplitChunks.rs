//! # Test::Compile::Bundle::RolldownBundleMapsPlatformAndSplitChunks: `Bundle::Rolldown` maps the platform spelling and the split-chunks gate

/// `Bundle::Rolldown` maps the platform spelling and the split-chunks gate.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Entry = Directory.path().join("entry.ts");

	std::fs::write(
		&Directory.path().join("shared.ts"),
		"export const Shared = 1;\n",
	)
	.expect("write shared");

	std::fs::write(
		&Entry,

		"export async function Load() { return (await import(\"./shared\")).Shared; }\n",
	)
	.expect("write entry");

	let Out_False = Directory.path().join("out-false");

	let Out_True = Directory.path().join("out-true");

	let mut Config = Configuration::Stage::Bundle::StageBundleRow::Rolldown();

	Config.Entries = vec![Entry.to_string_lossy().to_string()];

	Config.OutputFile = "{name}.js".to_string();

	Config.Format = "esmodule".to_string();

	Config.Platform = "browser".to_string();

	Config.SourceMap = false;

	Config.OutputDir = Out_False.to_string_lossy().to_string();

	Config.SplitChunks = false;

	let Outcome = Bundle::Rolldown::BundleRolldown::Fn()
		.Build(&Config)
		.expect("browser bundle");

	assert_eq!(Outcome.BundledFiles.len(), 1);

	assert!(std::path::Path::new(&Outcome.BundledFiles[0]).is_file());

	assert!(Outcome.SourceMapPath.is_none());

	for Platform in ["node", "neutral"] {
		Config.Platform = Platform.to_string();

		assert!(
			Bundle::Rolldown::BundleRolldown::Fn().Build(&Config).is_ok(),
			"platform {Platform}"
		);
	}

	let mut Bad_Platform = Config.clone();

	Bad_Platform.Platform = "unknown".to_string();

	assert!(
		Bundle::Rolldown::BundleRolldown::Fn().Build(&Bad_Platform).is_err(),
		"unknown platform must refuse"
	);

	let mut Bad_Format = Config.clone();

	Bad_Format.Format = "unknown".to_string();

	assert!(
		Bundle::Rolldown::BundleRolldown::Fn().Build(&Bad_Format).is_err(),
		"unknown format must refuse"
	);

	Config.Platform = "browser".to_string();

	Config.OutputDir = Out_True.to_string_lossy().to_string();

	Config.SplitChunks = true;

	assert_eq!(
		Bundle::Rolldown::BundleRolldown::Fn()
			.Build(&Config)
			.expect("split-chunks bundle")
			.BundledFiles
			.len(),
		1
	);

	let Count_JS = |Root: &std::path::Path| -> usize {
		walkdir::WalkDir::new(Root)
			.into_iter()
			.filter_map(Result::ok)
			.filter(|Each| {
				Each.path().extension().and_then(|Ext| Ext.to_str())
					== Some("js")
			})
			.count()
	};

	let Without_Split = Count_JS(&Out_False);

	let With_Split = Count_JS(&Out_True);

	assert_eq!(Without_Split, 1, "no split inlines the dynamic import");

	assert!(
		With_Split > Without_Split,
		"split chunks emits a shared chunk: {With_Split} vs {Without_Split}"
	);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
