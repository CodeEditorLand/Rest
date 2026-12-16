//! # Facts::Kinds: the fact families declared as patterns over the source AST
//!
//! ## What this is
//!
//! `Store::FactKind` rows: the source patterns the generic `Facts::Match`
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
	           Fields:&[&str],
	           Key:&str,
	           Derivation:&str| {
		Store::FactKind::Type {
			Id:String::from(Id),
			Node:String::from(Node),
			Callee:String::from(Callee),
			Arg:String::from(Arg),
			Form:String::from(Form),
			Fields:Fields.iter().map(|Each| Each.to_string()).collect(),
			Key:String::from(Key),
			Side:String::from("both"),
			Derivation:String::from(Derivation),
			Claimed:true,
		}
	};

	vec![
		Row(
			"Commands",
			"CallExpression",
			"registerCommand",
			"0",
			"Any",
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
			&["Id", "Service", "Module", "Line"],
			"Id",
			"oxc:registerChannel",
		),
		Row(
			"Proxies",
			"CallExpression",
			"createProxyIdentifier",
			"0",
			"Bare",
			&["Id", "Interface", "Module", "Line"],
			"Id",
			"oxc:createProxyIdentifier",
		),
		Row(
			"Keybindings",
			"CallExpression",
			"registerKeybindingRule",
			"0",
			"Any",
			&["Command", "Module", "Line"],
			"Command",
			"oxc:registerKeybindingRule",
		),
		Row(
			"ExtensionPoints",
			"CallExpression",
			"registerExtensionPoint",
			"0.extensionPoint",
			"Any",
			&["Id", "Owner", "Module", "Line"],
			"Id",
			"oxc:registerExtensionPoint",
		),
		Row(
			"Menus",
			"CallExpression",
			"appendMenuItem",
			"0",
			"Any",
			&["Command", "Group", "Module", "Line"],
			"Command",
			"oxc:appendMenuItem",
		),
	]
}