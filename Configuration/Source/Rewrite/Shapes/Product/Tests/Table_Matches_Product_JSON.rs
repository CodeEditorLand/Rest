//! # Rewrite::Shapes::Product::Tests::Table_Matches_Product_JSON: every product.json identity the derived table carries maps to the value `Element/Sky/Public/product.json` declares today

/// Every product.json identity the derived table carries maps to the value
/// `Element/Sky/Public/product.json` declares today.
#[test]
fn Table_Matches_Product_JSON() {
	let Path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../Sky/Public/product.json");

	let Text =
		std::fs::read_to_string(&Path).expect("product.json is readable");

	let JSON: serde_json::Value =
		serde_json::from_str(&Text).expect("product.json parses");

	let Field = |Name: &str| -> String {
		JSON.get(Name)
			.and_then(|Each| Each.as_str())
			.unwrap_or_else(|| panic!("product.json has {Name}"))
			.to_string()
	};

	let Expect = [
		("Code - OSS", Field("nameLong")),
		("code-oss", Field("applicationName")),
		(".vscode-oss", Field("dataFolderName")),
		(".vscode-oss-shared", Field("sharedDataFolderName")),
		("code-server-oss", Field("serverApplicationName")),
		(".vscode-server-oss", Field("serverDataFolderName")),
		("com.visualstudio.code.oss", Field("darwinBundleIdentifier")),
		("code-oss://", format!("{}://", Field("urlProtocol"))),
		("Microsoft.CodeOSS", format!("{}.Editor", Field("nameLong"))),
		("code-tunnel-oss", format!("{}-tunnel", Field("urlProtocol"))),
	];

	let Pairs = crate::Rewrite::Shapes::Product::Replacements::Pairs();

	for (From, To) in Expect {
		assert_eq!(
			Pairs
				.iter()
				.find(|(Each, _)| *Each == From)
				.map(|(_, Each)| Each.as_str()),
			Some(To.as_str()),
			"the derived table maps `{From}` to product.json's value"
		);
	}
}
