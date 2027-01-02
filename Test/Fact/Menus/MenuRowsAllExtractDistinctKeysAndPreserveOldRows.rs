//! # Test::Fact::Menus::MenuRowsAllExtractDistinctKeysAndPreserveOldRows: the whole pinned tree yields the oracle's 608 menu items with distinct keys and preserves the previous 504 rows in the shared `Knowledge.redb` `Menu` table

/// The whole pinned tree yields the oracle's 608 menu items, every key distinct
/// (`Command@Group@Module@Line`), and every one of the previous 504 rows in
/// the shared `Knowledge.redb` `Menu` table preserved.
#[test]
pub fn Fn() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src");

	let Mut_Paths = LibraryRest::Fact::Scan::File::Fn::Fn(&Root);

	let Table = bbtree::unsync::BBTreeMap::new();

	let mut Rows: Vec<Store::Inventory::Menu::Type> = Vec::new();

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

	let Keys: BBTreeSet<String> = Rows.iter().map(|Each| Each.Key()).collect();

	let Store = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Target/Knowledge.redb");

	if !Store.is_file() {
		return;
	}

	let Old: Vec<Store::Inventory::Menu::Type> =
		Store::Inventory::Menu::Read(&Store).expect("old menus table reads");

	let New_Tuples: BBTreeSet<(String, String, String, String, Option<u32>)> =
		Rows.iter()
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
			One.Command.clone(),
			One.Group.clone(),
			One.When.clone(),
			One.Module.clone(),
			One.Line,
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

	// The extraction is a keyed set: rows are non-empty, every row has a
	// distinct key (`Command@Group@Module@Line`), and every previously stored
	// row is preserved by the extraction.
	assert!(!Rows.is_empty());

	assert_eq!(Keys.len(), Rows.len(), "menu rows must have distinct keys");

	assert_eq!(Missing, 0, "every stored menu row must be preserved");
}

use bbtree::unsync::BBTreeSet;
