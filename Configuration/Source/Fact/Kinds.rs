//! # Fact::Kinds: the fact families declared as patterns over the source AST
//!
//! ## Contract
//!
//! - `Defaults() -> Vec<Store::FactKind::Type>`: the ten declared fact families
//!   (`Commands`, `Services`, `Channels`, `ChannelUse`, `RemoteServiceMain`,
//!   `RemoteServiceShared`, `Proxies`, `Keybindings`, `ExtensionPoints`,
//!   `Menus`) as `Store::FactKind` rows: node kind, callee or member name,
//!   argument position or `index.property`, callee form, value form, fields and
//!   key.
//! - `Static() -> &'static [Store::FactKind::Type]`: the same table built once
//!   and cached, for read-only callers (a per-file scan must not rebuild it).
//! - `MUST` mark every returned row `Claimed: true` and `Side: "both"`
//!   (mechanism: `Row` closure).
//!
//! ## Limits
//!
//! - This module only supplies the table; `Fact::Match` interprets it and
//!   `Store::FactKind` validates and writes rows.
//! - The row list is fixed at ten; adding a family means adding a row here.
//!
//! Because: the declarations live in the Element that holds OXC and reads the
//! source, while the store keeps the record and the table.

/// The fact families declared as patterns over the source AST.
pub fn Defaults() -> Vec<Store::FactKind::Type> {
	let Row = |ID:&str,

	           Node:&str,

	           Callee:&str,

	           Arg:&str,

	           Form:&str,

	           Value:&str,

	           Field:&[&str],

	           Key:&str,

	           Derivation:&str| {
		Store::FactKind::Type {
			Arg:String::from(Arg),

			Callee:String::from(Callee),

			Claimed:true,

			Derivation:String::from(Derivation),

			Field:R!(Texted_List(Field)),

			Form:String::from(Form),

			ID:String::from(ID),

			Key:String::from(Key),

			Node:String::from(Node),

			Side:String::from("both"),

			Value:String::from(Value),
		}
	};

	vec![
		Row(
			"Commands",
			"CallExpression",
			"registerCommand",
			"0",
			"Any",
			"Literal",
			&["Id", "Module", "Line"],
			"Id",
			"oxc:registerCommand",
		),
		Row(
			"Services",
			"VariableDeclarator",
			"createDecorator",
			"0",
			"Any",
			"Literal",
			&["Id", "Symbol", "Module", "Line"],
			"Id",
			"oxc:createDecorator",
		),
		Row(
			"Channels",
			"CallExpression",
			"registerChannel",
			"0",
			"Member",
			"Literal",
			&["Id", "Service", "Module", "Line"],
			"Id",
			"oxc:registerChannel",
		),
		Row(
			"ChannelUse",
			"CallExpression",
			"getChannel",
			"0",
			"Any",
			"Const",
			&["Id", "Module", "Line"],
			"Id",
			"oxc:getChannel",
		),
		Row(
			"RemoteServiceMain",
			"CallExpression",
			"registerMainProcessRemoteService",
			"0",
			"Any",
			"Const",
			&["Id", "Module", "Line"],
			"Id",
			"oxc:registerMainProcessRemoteService",
		),
		Row(
			"RemoteServiceShared",
			"CallExpression",
			"registerSharedProcessRemoteService",
			"0",
			"Any",
			"Const",
			&["Id", "Module", "Line"],
			"Id",
			"oxc:registerSharedProcessRemoteService",
		),
		Row(
			"Proxies",
			"CallExpression",
			"createProxyIdentifier",
			"0",
			"Bare",
			"Literal",
			&["Id", "Interface", "Module", "Line"],
			"Id",
			"oxc:createProxyIdentifier",
		),
		Row(
			"Keybindings",
			"CallExpression",
			"registerKeybindingRule,registerCommandAndKeybindingRule",
			"0.id",
			"Any",
			"Const",
			&["Command", "Key", "When", "Platform", "Module", "Line"],
			"Command",
			"oxc:registerKeybindingRule",
		),
		Row(
			"ExtensionPoints",
			"CallExpression",
			"registerExtensionPoint",
			"0.extensionPoint",
			"Any",
			"Literal",
			&["Id", "Owner", "Module", "Line"],
			"Id",
			"oxc:registerExtensionPoint",
		),
		Row(
			"Menus",
			"CallExpression",
			"appendMenuItem,appendMenuItems",
			"1.command",
			"Any",
			"Text",
			&["Command", "Group", "When", "Module", "Line"],
			"Command",
			"oxc:appendMenuItem",
		),
	]
}

/// The default table built once and cached, for read-only callers.
///
/// A per-file scan passes this slice to `Fact::Match` instead of rebuilding
/// the rows (hundreds of allocations) on every file.
pub fn Static() -> &'static [Store::FactKind::Type] {
	static Cached:std::sync::OnceLock<Vec<Store::FactKind::Type>> =
		std::sync::OnceLock::new();

	Cached.get_or_init(Defaults)
}
