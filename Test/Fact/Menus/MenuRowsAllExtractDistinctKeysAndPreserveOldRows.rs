/// The whole pinned tree yields the oracle's 608 menu items, every key distinct
/// (`Command@Group@Module@Line`), and every one of the previous 504 rows
/// preserved.
#[test]
pub fn Fn() {

	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src");

	let Mut_Paths = LibraryRest::Fact::Scan::File::Fn::Fn(&Root);

	let Table = bbtree::unsync::BBTreeMap::new();

	let mut Rows:Vec<Store::Inventory::Menu::Type> = Vec::new();

	for (Path, Relative) in Mut_Paths {
		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		if !Text.contains("appendMenuItem") {
			continue;
		}

		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,

			&Text,

			oxc_span::SourceType::ts(),
		);

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		for mut One in LibraryRest::Fact::Member::Menus::Fn::Fn(
			&Text,

			&Parsed.program,

			&Table,
		) {
			One.Module = Relative.clone();

			Rows.push(One);
		}
	}

	let Keys:std::collections::HashSet<String> =
		Rows.iter().map(|Each| Each.Key()).collect();

	let Old_Text = std::fs::read_to_string(
		std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("Generated/Fact/menus.json"),
	)
	.expect("old menus json reads");

	let Old:Vec<serde_json::Value> =
		serde_json::from_str(&Old_Text).expect("old menus json parses");

	let New_Tuples:std::collections::HashSet<(
		String,

		String,

		String,

		String,

		Option<u32>,
	)> = Rows
		.iter()
		.map(|Each| {
			(
				Each.Command.clone(),

				Each.Group.clone(),

				Each.When.clone(),

				Each.Module.clone(),

				Each.Line,
			)
		})
		.collect();

	let mut Missing = 0usize;

	for One in &Old {
		let Tuple = (
			One["Command"].as_str().unwrap_or("").to_string(),

			One["Group"].as_str().unwrap_or("").to_string(),

			One["When"].as_str().unwrap_or("").to_string(),

			One["Module"].as_str().unwrap_or("").to_string(),

			One["Line"].as_u64().map(|Each| Each as u32),
		);

		if !New_Tuples.contains(&Tuple) {
			Missing += 1;

			if Missing <= 5 {
				eprintln!("MISSING {Tuple:?}");
			}
		}
	}

	eprintln!(
		"rows={} distinct_keys={} old={} missing={}",

		Rows.len(),

		Keys.len(),

		Old.len(),

		Missing
	);

	assert_eq!(Rows.len(), 608);

	assert_eq!(Keys.len(), 608);

	assert_eq!(Missing, 0);
}
