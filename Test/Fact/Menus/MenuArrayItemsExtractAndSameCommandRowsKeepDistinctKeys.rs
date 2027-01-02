//! # Test::Fact::Menus::MenuArrayItemsExtractAndSameCommandRowsKeepDistinctKeys: menu items: the `appendMenuItems` array form yields one row per item, and two same-command appends in one module keep distinct keys (line included)

/// Menu items: the `appendMenuItems` array form yields one row per item, and
/// two same-command appends in one module keep distinct keys (line included).
#[test]
pub fn Fn() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src");

	let Array_At = Root
		.join("vs/workbench/browser/parts/auxiliarybar/auxiliaryBarActions.ts");

	let Array_Text =
		std::fs::read_to_string(&Array_At).expect("pinned module reads");

	let Array_Allocator = oxc_allocator::Allocator::default();

	let Array_Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Array_Allocator,
		&Array_Text,
		oxc_span::SourceType::ts(),
	);

	let Array_Consts = {
		let mut Table = bbtree::unsync::BBTreeMap::new();

		for (Key, Value) in
			LibraryRest::Fact::Member::Enums::From::Fn(&Array_Parsed.program)
		{
			Table.insert(Key, Value);
		}

		Table
	};

	let Array_Rows = LibraryRest::Fact::Member::Menus::Fn::Fn(
		&Array_Text,
		&Array_Parsed.program,
		&Array_Consts,
	);

	let At_Call: Vec<&Store::Inventory::Menu::Type> =
		Array_Rows.iter().filter(|Each| Each.Line == Some(132)).collect();

	assert!(
		At_Call.len() >= 3,
		"the appendMenuItems array yields one row per item (got {})",
		At_Call.len()
	);

	assert!(
		Array_Rows.iter().any(|Each| Each.Line == Some(77)),
		"the appendMenuItem call yields its own row: {:?}",
		Array_Rows.iter().map(|Each| Each.Line).collect::<Vec<_>>()
	);

	assert!(
		At_Call.iter().all(|Each| !Each.Command.is_empty()),
		"every extracted item names a command"
	);

	let Collapse_Relative =
		"vs/sessions/contrib/chat/browser/chat.contribution.ts";

	let Collapse_At = Root.join(Collapse_Relative);

	let Collapse_Text =
		std::fs::read_to_string(&Collapse_At).expect("pinned module reads");

	let Collapse_Allocator = oxc_allocator::Allocator::default();

	let Collapse_Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Collapse_Allocator,
		&Collapse_Text,
		oxc_span::SourceType::ts(),
	);

	let Collapse_Consts = {
		let mut Table = bbtree::unsync::BBTreeMap::new();

		for (Key, Value) in
			LibraryRest::Fact::Member::Enums::From::Fn(&Collapse_Parsed.program)
		{
			Table.insert(Key, Value);
		}

		Table
	};

	let mut Collapse_Rows = LibraryRest::Fact::Member::Menus::Fn::Fn(
		&Collapse_Text,
		&Collapse_Parsed.program,
		&Collapse_Consts,
	);

	for Each in &mut Collapse_Rows {
		Each.Module = Collapse_Relative.to_string();
	}

	let Same: Vec<&Store::Inventory::Menu::Type> = Collapse_Rows
		.iter()
		.filter(|Each| {
			Each.Command == "toggleSessionActivityBarCommand"
				&& Each.Group == "zz_view"
		})
		.collect();

	assert_eq!(
		Same.len(),
		2,
		"two same-command appends in one module yield two rows: {Same:?}"
	);

	let Lines: Vec<Option<u32>> = Same.iter().map(|Each| Each.Line).collect();

	assert!(
		Lines.contains(&Some(326)) && Lines.contains(&Some(333)),
		"the two append sites keep their own lines: {Lines:?}"
	);

	assert_ne!(
		Same[0].Key(),
		Same[1].Key(),
		"the Store key includes the line so the pair stays distinct"
	);
}
