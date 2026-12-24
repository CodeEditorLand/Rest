/// `Define::Rules` reads a product freeze row into default, receiver and
/// parameter rules and `Define::Fn` folds a member read.
#[test]
pub fn Fn() {
	let At = std::env::temp_dir()
		.join(format!("rest-define-product-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	let mut Row = Store::Build::Freeze::Type {
		Derivation:"Element/Sky/Public/product.json".to_string(),

		Digest:String::new(),

		ID:"macos-arm64-desktop/Product/product/dataFolderName".to_string(),

		Key:"dataFolderName".to_string(),

		Kind:"Product".to_string(),

		Target:"product".to_string(),

		Value:"\".fiddee\"".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Row.Digest = Store::Build::Freeze::Digest_For::Fn(&Row);

	Store::Build::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Rules = Define::Rules::Fn(&At, None).expect("rules");

	assert_eq!(Rules.len(), 3);

	let Member =
		Rules.iter().find(|Each| Each.Object.is_empty()).expect("member rule");

	assert_eq!(Member.Export, "default");

	assert_eq!(Member.Member, "dataFolderName");

	assert_eq!(
		Rules
			.iter()
			.find(|Each| Each.Object == "this.productService")
			.expect("receiver rule")
			.Member,
		"dataFolderName"
	);

	assert_eq!(
		Rules
			.iter()
			.find(|Each| Each.Object == "productService")
			.expect("parameter rule")
			.Member,
		"dataFolderName"
	);

	let Out = Define::Fn::Fn(
		"import product from \"../../product/common/product.js\";\nconst Dir \
		 = product.dataFolderName;\n",
		"vs/platform/environment/common/environmentService.js",
		&Rules,
	)
	.expect("parses")
	.expect("the product rule owns the module");

	assert!(!Out.contains("product.dataFolderName"), "{Out}");

	assert!(Out.contains("const Dir = \".fiddee\";"), "{Out}");

	assert!(!Out.contains("product/common/product.js"), "{Out}");

	let _ = std::fs::remove_file(&At);
}

use LibraryRest::Define;

use crate::Support::Rule::Fn as Rule;
use crate::Support::GlobalRule::Fn as GlobalRule;
