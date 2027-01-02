//! # Policy::Schema::Tests::Product_Replacements_Use_Generated_Product_Identity: product replacements use the generated ProductIdentity application name

#[test]
fn Fn() {
	let Pairs = crate::Rewrite::Shapes::Product::Replacements::Pairs();

	assert_eq!(
		Pairs
			.iter()
			.find(|(From, _)| *From == "code-oss")
			.map(|(_, To)| To.as_str()),
		Some(Common::Generated::ProductIdentity::ProductApplicationName)
	);
}
