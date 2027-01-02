//! # Rewrite::Shapes::Product::Tests::Gallery_Program_Matches_Product_JSON: the rendered boot gallery program carries the product document's `extensionsGallery`, refuses a document without one, and `Backfill` installs the generated constant

/// The rendered boot gallery program carries exactly the authored product
/// document's `extensionsGallery`, refuses a document without one, and the
/// `Backfill` fragment installs the generated constant instead of holding a
/// second gallery URL literal.
#[test]
fn Gallery_Program_Matches_Product_JSON() {
	let Path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../Sky/Public/product.json");

	let Text =
		std::fs::read_to_string(&Path).expect("product.json is readable");

	let Product: serde_json::Value =
		serde_json::from_str(&Text).expect("product.json parses");

	let Rendered = super::super::Gallery_Program::Render(&Product)
		.expect("gallery program renders");

	let Prefix = "const __LandGallery = ";

	assert!(Rendered.starts_with(Prefix), "{Rendered}");

	assert!(Rendered.ends_with(";\n"), "{Rendered}");

	let Parsed: serde_json::Value =
		serde_json::from_str(&Rendered[Prefix.len()..Rendered.len() - 2])
			.expect("rendered gallery is JSON");

	assert_eq!(Parsed, Product["extensionsGallery"]);

	assert_eq!(
		Parsed["serviceUrl"],
		Product["extensionsGallery"]["serviceUrl"]
	);

	assert!(
		super::super::Gallery_Program::Render(&serde_json::json!({})).is_err()
	);

	let Fragment = std::fs::read_to_string(
		std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Configuration/Source/Rewrite/Program/Boot/Backfill.ts"),
	)
	.expect("Backfill.ts is readable");

	assert!(
		Fragment.contains("__LandGallery"),
		"Backfill installs the generated gallery constant"
	);

	assert!(
		!Fragment.contains("open-vsx.org"),
		"Backfill carries no gallery URL literal"
	);

	let Provider = std::fs::read_to_string(
		std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
			"Configuration/Source/Substitute/Provider/ExtensionGalleryService/\
			 Function/Gallery/DetailsLink.ts",
		),
	)
	.expect("DetailsLink.ts is readable");

	assert!(
		Provider.contains("__LAND_EXTENSIONS_GALLERY__"),
		"the gallery provider reads the generated gallery object"
	);

	assert!(
		!Provider.contains("open-vsx.org"),
		"the gallery provider carries no registry URL literal"
	);
}
