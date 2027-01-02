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

	let Previous_Store = std::env::var("LAND_STORE").ok();

	let Previous_Flavor = std::env::var("ProductFlavor").ok();

	// SAFETY: this test is the only writer of these variables in its process.
	unsafe {
		std::env::set_var(
			"LAND_STORE",
			Temp.path().join("absent-Knowledge.redb"),
		);

		std::env::set_var("ProductFlavor", "test");
	}

	let Product = LibraryRest::Server::Product::Fn::Fn(&Out, false, false);

	let Report = Product.Configured(&Out);

	match Previous_Store {
		Some(Value) => unsafe { std::env::set_var("LAND_STORE", Value) },

		None => unsafe { std::env::remove_var("LAND_STORE") },
	}

	match Previous_Flavor {
		Some(Value) => unsafe { std::env::set_var("ProductFlavor", Value) },

		None => unsafe { std::env::remove_var("ProductFlavor") },
	}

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
