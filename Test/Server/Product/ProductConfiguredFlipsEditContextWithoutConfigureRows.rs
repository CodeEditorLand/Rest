//! # Test::Server::Product::ProductConfiguredFlipsEditContextWithoutConfigureRows: with no `Configure` Freeze row the product resolves the declared `editContext` witness and `Product::Configured` flips the `editorOptions.js` registration

/// With no `Configure` Freeze row the product resolves the declared
/// `editContext` witness, and `Product::Configured` flips the real-shaped
/// `editorOptions.js` registration and writes the marker.
#[test]
pub fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Out = Temp.path().join("out");

	let Module = Out.join("vs/editor/common/config/editorOptions.js");

	std::fs::create_dir_all(Module.parent().expect("module parent"))
		.expect("module dir");

	std::fs::write(
		&Module,
		concat!(
			"register(new EditorBooleanOption(EditorOption.editContext, ",
			"\"editContext\", true, { description: \"x\" }));\n",
		),
	)
	.expect("write editorOptions.js");

	let _Serial = TestSupport::Serial::Fn();

	let Store_Text = Temp
		.path()
		.join("absent-Knowledge.redb")
		.to_string_lossy()
		.to_string();

	let Store_Guard =
		TestSupport::Environment::Set::Fn("LAND_STORE", Some(Store_Text.as_str()));

	let Flavor_Guard =
		TestSupport::Environment::Set::Fn("ProductFlavor", Some("test"));

	let Product = LibraryRest::Server::Product::Fn::Fn(&Out, false, false);

	let Report = Product.Configured(&Out);

	drop(Store_Guard);

	drop(Flavor_Guard);

	assert_eq!(
		Product.Configure_Selections,
		LibraryRest::Configure::Witness::Fn(),
		"the source-derived editContext witness is the default"
	);

	// The fixture contains only editorOptions.js, so Substitute contracts for
	// other VS Code modules legitimately report no matching module. The
	// editorOptions module itself must not be refused.
	assert!(
		!Report
			.Refused
			.iter()
			.any(|Each| Each.Module.contains("editorOptions")),
		"editorOptions is not refused: {:?}",
		Report.Refused
	);

	let Flipped =
		std::fs::read_to_string(&Module).expect("the module is readable");

	assert!(
		Flipped.starts_with(LibraryRest::Configure::EditContext::Marker::Const),
		"the flip marker is written: {Flipped}"
	);

	assert!(
		Flipped.contains("\"editContext\", false"),
		"the editContext default is false: {Flipped}"
	);

	assert!(
		!Flipped.contains("\"editContext\", true"),
		"the editContext default is no longer true: {Flipped}"
	);
}
