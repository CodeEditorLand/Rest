//! # Test::FactScanCache::Precedence: enum/const table precedence in walk order
//!
//! ## Contract
//!
//! - Two files declaring the same enum member and the same all-caps constant
//!   resolve through the scan's merged table to the later file's value in each
//!   category (mechanism: `Hosted::Remap::GroupByKey::Fn` with
//!   `CollisionPolicy::LastWinsSequential` in `Fact::Scan::Run::With`).
//! - `LastWinsSequential_Pins_Enum_Then_Const_Order`: the merge stream feeds
//!   all enum entries before all const entries; within a category the later
//!   file wins, and a const entry overrides an enum entry with the same key.
//!
//! ## Limits
//!
//! - Real extraction gives enum keys `Enum.Member` (with a dot) and const keys
//!   `NAME` (a binding identifier), so a real const key cannot collide with a
//!   real enum key; the const-over-enum assertion uses the same synthetic entry
//!   stream and policy the scan uses rather than a TypeScript fixture.
//! - The full-scan fixture observes resolved command ids only; it does not
//!   inspect the private enum table.

use Hosted::Remap::{
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	Entry::Entry,
	GroupByKey,
	KeepKey::KeepKey,
};

use LibraryRest::Fact::Analysis::Kinds::Defaults;

use super::Support::Scratch;

struct NeverCombine;

impl Combine for NeverCombine {

	type Value = String;

	fn Combine(&self, _Left: String, _Right: String) -> String {
		unreachable!("LastWinsSequential never invokes the combine")
	}
}

#[test]
pub fn Two_Files_Later_File_Wins_For_Enum_And_Const_Keys() {

	let Scratch = Scratch::New("precedence");

	Scratch.Write(
		"vs/product/a.ts",

		"export const enum SharedEnum {\n\tValue = 'enum-first',\n}\n\n\
		 export const SHARED_COMMAND = 'const-first';\n",
	);

	Scratch.Write(
		"vs/product/b.ts",

		"export const enum SharedEnum {\n\tValue = 'enum-second',\n}\n\n\
		 export const SHARED_COMMAND = 'const-second';\n",
	);

	Scratch.Write(
		"vs/product/consumer.ts",

		"export function activate():void {\n\tregisterCommand(SharedEnum.Value, \
		 () => {});\n\tregisterCommand(SHARED_COMMAND, () => {});\n}\n",
	);

	let Kinds = Defaults::Fn();

	let Outcome = Scratch.Run(&Kinds, &Scratch.Config(false));

	let IDs: Vec<String> =
		Outcome.Commands.iter().map(|Each| Each.ID.clone()).collect();

	assert!(
		IDs.contains(&String::from("enum-second")),

		"the later file wins for the enum key; got {IDs:?}"
	);

	assert!(
		!IDs.contains(&String::from("enum-first")),

		"the earlier enum value is replaced; got {IDs:?}"
	);

	assert!(
		IDs.contains(&String::from("const-second")),

		"the later file wins for the const key; got {IDs:?}"
	);

	assert!(
		!IDs.contains(&String::from("const-first")),

		"the earlier const value is replaced; got {IDs:?}"
	);
}

#[test]
pub fn LastWinsSequential_Pins_Enum_Then_Const_Order() {

	// The same order `Fact::Scan::Run::With` feeds: every file's enum pairs
	// first in walk order, then every file's const pairs in walk order.
	let Entries = vec![
		Entry::New(String::from("Shared.Value"), String::from("enum-first")),

		Entry::New(String::from("Shared.Override"), String::from("enum-value")),

		Entry::New(String::from("Shared.Value"), String::from("enum-second")),

		Entry::New(String::from("SHARED_COMMAND"), String::from("const-first")),

		Entry::New(
			String::from("Shared.Override"),

			String::from("const-value"),
		),

		Entry::New(
			String::from("SHARED_COMMAND"),

			String::from("const-second"),
		),
	];

	let Table = GroupByKey::Fn(
		Entries,

		&KeepKey::<String>::New(),

		CollisionPolicy::<NeverCombine>::LastWinsSequential,
	)
	.expect("last wins");

	assert_eq!(Table.len(), 3);

	assert_eq!(
		Table.get("Shared.Value").map(|Value| Value.as_str()),

		Some("enum-second")
	);

	assert_eq!(
		Table.get("SHARED_COMMAND").map(|Value| Value.as_str()),

		Some("const-second")
	);

	assert_eq!(
		Table.get("Shared.Override").map(|Value| Value.as_str()),

		Some("const-value")
	);
}
