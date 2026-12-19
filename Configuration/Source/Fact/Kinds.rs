//! # Fact::Kinds: the fact families declared as patterns over the source AST
//!
//! ## What this is
//!
//! `Store::FactKind` rows: the source patterns the generic `Fact::Match`
//! matcher interprets (node kind, callee or member name, argument position or
//! `index.property`, the callee form). The declarations live here, in the
//! Element that holds OXC and reads the source; the store keeps the record and
//! the table.
//!
//! ## What it refuses
//!
//! - A kind without an id, node or derivation: refused at write.

/// The fact families declared as patterns over the source AST.
pub fn Defaults() -> Vec<Store::FactKind::Type> {
	let Row = |Id:&str,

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

			Id:String::from(Id),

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
