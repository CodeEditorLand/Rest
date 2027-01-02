//! # Test::Rewrite::Program::Boot::BootMainRendersAnchorAndHostInvoke: Boot/Main renders the real `result.main(configuration)` anchor and the bridge host invoke, with no placeholders left behind

/// Boot/Main renders the real `result.main(configuration)` anchor and the
/// bridge host invoke, with no placeholders left behind.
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

	assert!(
		Out.contains("await result.main(configuration);"),
		"Boot/Main must await the matched anchor call: {Out}"
	);

	assert!(
		Out.contains("__LAND_HOST__"),
		"the host invoke must resolve through the bridge-installed host seam: {Out}"
	);

	assert!(
		!Out.contains("__LAND_ANCHOR__"),
		"Boot/Main must not keep the anchor placeholder: {Out}"
	);

	assert!(
		!Out.contains("__LAND_HOST_INVOKE__"),
		"Boot/Main must not keep the host invoke placeholder: {Out}"
	);

	assert!(
		Out.contains("land:wb:main"),
		"Boot/Main must keep its pre-main mark: {Out}"
	);

	assert!(
		Out.contains("land:wb:mainDone"),
		"Boot/Main must keep its post-main mark: {Out}"
	);

	assert!(
		Out.contains("land:wb:mainError"),
		"Boot/Main must keep its error mark: {Out}"
	);

	let Direct = Rewrite::Shapes::Program::Render::Render_Program::Fn(
		"await __LAND_ANCHOR__;\nconst HostInvoke = () => __LAND_HOST_INVOKE__;\n",
		"result.main(configuration)",
		&[],
	);

	assert!(
		Direct.contains("await result.main(configuration);"),
		"a top-level await fragment must substitute the anchor: {Direct}"
	);

	assert!(
		Direct.contains("__LAND_HOST__"),
		"a top-level await fragment must substitute the host invoke: {Direct}"
	);

	assert!(
		!Direct.contains("__LAND_ANCHOR__")
			&& !Direct.contains("__LAND_HOST_INVOKE__"),
		"a top-level await fragment must not keep placeholders: {Direct}"
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
