//! # Fact::Member::Menus::Fn: collect the menu items from one parsed program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, &BBTreeMap) -> Vec<Store::Inventory::Menu::Type>`:
//!   walks every call whose callee's last name is `appendMenuItem` or
//!   `appendMenuItems` and records one row per appended item in source order,
//!   with `Command`, `Group`, `When` and the call's 1-based `Line`.
//!
//! ## Limits
//!
//! - `Module` is left empty; `Fact::Scan::Collect` fills it from the file.

/// Collect the menu items from one parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Consts: &BBTreeMap<String, String>,
) -> Vec<Store::Inventory::Menu::Type> {
	let mut Collector = Collector {
		Consts,

		Lines:
			crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow::New(
				Text,
			),

		Out: Vec::new(),

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::MenusCollectorRow as Collector;
