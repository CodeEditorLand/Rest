//! # Fact::Declaration::Commands::From: collect the registered commands from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Store::Contract::Command::Type>`: collects
//!   command ids with an empty cross-file constant table.
//! - `With(<Text>, &Program, &BBTreeMap) ->
//!   Vec<Store::Contract::Command::Type>`: collects ids from
//!   `registerCommand`/`registerCommandAlias` (bare, member or object form),
//!   `new APICommand` (public id `oxc:APICommand`, internal target
//!   `oxc:APICommandTarget`), `registerAction2`/`toAction`/`super({id})` action
//!   classes and static `ID`s, and
//!   `registerCommandAndKeybindingRule`/`registerKeybindingRule` objects, each
//!   with the line of the call or declaration.
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty; only `ID`, `Line` and
//!   `Derivation` are filled.
//! - No general constant evaluation: only literals, identifiers, static members
//!   and object `id` properties resolve.
//! - An empty resolved id emits no row: `registerKeybindingRule({ id: '' })` is
//!   a keybinding-only rule, not a command registration.

/// Collect the registered commands from one parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Contract::Command::Type> {
	let Enums = BBTreeMap::new();

	With(Text, Program, &Enums)
}

/// Collect the registered commands from one parsed program and the cross-file
/// constant/enum table.
pub fn With<'a, 'e>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Enums: &'e BBTreeMap<String, String>,
) -> Vec<Store::Contract::Command::Type> {
	let mut Collector = Collector {
		Action_Depth: 0,

		Consts: BBTreeMap::new(),

		Enums,

		Out: Vec::new(),

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::CommandsCollectorRow as Collector;
