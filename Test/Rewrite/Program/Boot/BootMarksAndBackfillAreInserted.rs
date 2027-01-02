//! # Test::Rewrite::Program::Boot::BootMarksAndBackfillAreInserted: the boot marks and configuration backfill are inserted and a second run is `AlreadyPresent`

/// The boot marks and configuration backfill are inserted and a second run is
/// `AlreadyPresent`.
#[test]
pub fn Fn() {
	let Out = match Rewrite::Shapes::Program::Fn(
		concat!(
			"async function load() {\n",

			"const configuration = await resolveWindowConfiguration();\n",

			"setupNLS(configuration);\n",

			"const result = await import(workbenchUrl);\n",

			"result.main(configuration);\n",

			"}\n",
		),

		Rewrite::Shapes::Program::Marker::Boot_Marker::Const,

		Rewrite::Shapes::Program::Boot::Boot::Fn(),
	) {
		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => {
			Each
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.contains("land:error:rejection:"));

	assert!(Out.contains("land:wb:resolveConfig"));

	assert!(Out.contains("configuration.backupPath"));

	assert!(
		Out.contains("configuration.backupPath !== void 0")
			|| Out.contains("configuration.backupPath !== undefined"),
		"backupPath backfill must leave undefined untouched (esbuild lowers `!== undefined` to `!== void 0`)"
	);

	assert!(
		Out.contains("configuration.product.extensionsGallery"),
		"the backfill seeds the gallery when the product carries none"
	);

	assert!(
		Out.contains("const __LandGallery = "),
		"the build-generated gallery constant from Sky/Public/product.json is prepended to the backfill fragment"
	);

	assert!(
		Out.contains("configuration.product.extensionsGallery = __LandGallery"),
		"the backfill installs the generated gallery constant"
	);

	assert!(
		Out.contains("https://open-vsx.org/extension/{publisher}/{name}")
			&& Out.contains("https://open-vsx.org/api"),
		"the generated gallery carries the Open VSX endpoints from product.json"
	);

	assert!(
		Out.contains("!configuration.product.extensionsGallery"),
		"an existing extensionsGallery is left untouched"
	);

	assert!(Out.contains("await result.main(configuration);"));

	assert!(Out.contains("land:wb:main"));

	assert!(
		Out.contains("__LAND_HOST__"),
		"the boot invoke resolves through the bridge-installed host seam"
	);

	assert!(
		!Out.contains("__TAURI_INTERNALS__"),
		"the boot invoke is not a hardcoded Tauri probe"
	);

	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			&Out,

			Rewrite::Shapes::Program::Marker::Boot_Marker::Const,

			Rewrite::Shapes::Program::Boot::Boot::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
