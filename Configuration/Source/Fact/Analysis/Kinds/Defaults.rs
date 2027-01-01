//! # Fact::Analysis::Kinds::Defaults: the ten declared fact families
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Store::Knowledge::FactKind::Type>`: the ten declared fact
//!   families (`Commands`, `Services`, `Channels`, `ChannelUse`,
//!   `RemoteServiceMain`, `RemoteServiceShared`, `Proxies`, `Keybindings`,
//!   `ExtensionPoints`, `Menus`) as `Store::Knowledge::FactKind` rows.
//! - `MUST` mark every returned row `Claimed: true` and `Side: "both"`
//!   (mechanism: `Row` closure).
//!
//! ## Limits
//!
//! - The row list is fixed at ten; adding a family means adding a row here.

/// The fact families declared as patterns over the source AST.
pub fn Fn() -> Vec<Store::Knowledge::FactKind::Type> {

	let Row = |ID:&str,

	           Node:&str,

	           Callee:&str,

	           Arg:&str,

	           Form:&str,

	           Value:&str,

	           Field:&[&str],

	           Key:&str,

	           Derivation:&str| {
		Store::Knowledge::FactKind::Type {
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

			&["ID", "Module", "Line"],

			"ID",

			"oxc:registerCommand",
		),

		Row(
			"Services",

			"VariableDeclarator",

			"createDecorator",

			"0",

			"Any",

			"Literal",

			&["ID", "Symbol", "Module", "Line"],

			"ID",

			"oxc:createDecorator",
		),

		Row(
			"Channels",

			"CallExpression",

			"registerChannel",

			"0",

			"Member",

			"Literal",

			&["ID", "Service", "Module", "Line"],

			"ID",

			"oxc:registerChannel",
		),

		Row(
			"ChannelUse",

			"CallExpression",

			"getChannel",

			"0",

			"Any",

			"Const",

			&["ID", "Module", "Line"],

			"ID",

			"oxc:getChannel",
		),

		Row(
			"RemoteServiceMain",

			"CallExpression",

			"registerMainProcessRemoteService",

			"0",

			"Any",

			"Const",

			&["ID", "Module", "Line"],

			"ID",

			"oxc:registerMainProcessRemoteService",
		),

		Row(
			"RemoteServiceShared",

			"CallExpression",

			"registerSharedProcessRemoteService",

			"0",

			"Any",

			"Const",

			&["ID", "Module", "Line"],

			"ID",

			"oxc:registerSharedProcessRemoteService",
		),

		Row(
			"Proxies",

			"CallExpression",

			"createProxyIdentifier",

			"0",

			"Bare",

			"Literal",

			&["ID", "Interface", "Module", "Line"],

			"ID",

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

			&["ID", "Owner", "Module", "Line"],

			"ID",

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
