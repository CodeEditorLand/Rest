//! # Fact::Upstream::Contribution::Projection::Render::TypeScript: render the generated TypeScript contribution registry
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> String`: renders the deterministic TypeScript
//!   artifact with schema, digest, source and count constants, typed command
//!   rows and `ContributionCommandOf`, the keybinding rows and the classified
//!   contributes section rows, prefixed by the provenance header.
//!
//! ## Limits
//!
//! - Pure text rendering through the shared `Syntactic::TypeScript` emitter; no
//!   file or store access.

/// Render the folded TypeScript projection: the typed command dispatch rows,
/// keybinding rows and classified contributes section rows plus the schema,
/// digest, source and count constants.
pub fn Fn(Model: &Model::Struct) -> String {
	let Gateway_Count = Model
		.Commands
		.iter()
		.filter(|Each| {
			Each.Routed
				|| Each.Handler_Key == "Relay"
				|| !Each.Arguments.is_empty()
		})
		.count();

	let Command_Rows: Vec<TypeScript_Value> = Model
		.Commands
		.iter()
		.map(|Row| {
			TypeScript_Value::Object(vec![
				(String::from("ID"), TypeScript_String::Fn(&Row.ID)),
				(String::from("Side"), TypeScript_String::Fn(&Row.Side)),
				(String::from("Source"), TypeScript_String::Fn(&Row.Source)),
				(String::from("Owner"), TypeScript_String::Fn(&Row.Owner)),
				(
					String::from("Dispatch"),
					TypeScript_String::Fn(&Row.Dispatch),
				),
				(String::from("Reply"), TypeScript_String::Fn(&Row.Reply)),
				(
					String::from("Handler_Key"),
					TypeScript_String::Fn(&Row.Handler_Key),
				),
				(
					String::from("Arguments"),
					TypeScript_String::Fn(&Row.Arguments),
				),
				(String::from("Routed"), TypeScript_Value::Bool(Row.Routed)),
				(
					String::from("Capability"),
					TypeScript_String::Fn(&Row.Capability),
				),
				(String::from("State"), TypeScript_String::Fn(&Row.State)),
				(String::from("Reason"), TypeScript_String::Fn(&Row.Reason)),
			])
		})
		.collect();

	let Section_Rows: Vec<TypeScript_Value> = Model
		.Sections
		.iter()
		.map(|Row| {
			TypeScript_Value::Object(vec![
				(String::from("Name"), TypeScript_String::Fn(&Row.Name)),
				(String::from("Route"), TypeScript_String::Fn(&Row.Route)),
				(
					String::from("Extensions"),
					TypeScript_Value::Number(Row.Extensions as f64),
				),
				(
					String::from("Count"),
					TypeScript_Value::Number(Row.Count as f64),
				),
				(
					String::from("Entries"),
					TypeScript_Value::Number(Row.Entries as f64),
				),
			])
		})
		.collect();

	let Keybinding_Rows: Vec<TypeScript_Value> = Model
		.Keybindings
		.iter()
		.map(|Row| {
			TypeScript_Value::Object(vec![
				(String::from("Command"), TypeScript_String::Fn(&Row.Command)),
				(String::from("Key"), TypeScript_String::Fn(&Row.Key)),
				(String::from("When"), TypeScript_String::Fn(&Row.When)),
				(
					String::from("Platform"),
					TypeScript_String::Fn(&Row.Platform),
				),
				(String::from("Owner"), TypeScript_String::Fn(&Row.Owner)),
			])
		})
		.collect();

	let Command_Of = TypeScript_Section::Const(
		"ContributionCommandOf",

		true,

		None,

		None,

		TypeScript_Value::Raw("(ID: string): ContributionCommand | undefined => {\n\tlet Low = 0;\n\tlet High = CONTRIBUTION_COMMANDS.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >> 1;\n\t\tconst Each = CONTRIBUTION_COMMANDS[Middle]!;\n\t\tif (Each.ID === ID) return Each;\n\t\tif (Each.ID < ID) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n}".to_string()),
	);

	let Sections = vec![
		TypeScript_Section::Const(
			"CONTRIBUTION_SCHEMA",
			true,
			None,
			None,
			TypeScript_String::Fn(&Model.Schema),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_DIGEST",
			true,
			None,
			None,
			TypeScript_String::Fn(&Model.Digest),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_SOURCE",
			true,
			None,
			None,
			TypeScript_String::Fn(Constant::Source_Path::Const),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_COMMAND_COUNT",
			true,
			None,
			None,
			TypeScript_Value::Number(Model.Commands.len() as f64),
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_GATEWAY_COUNT",
			true,
			None,
			None,
			TypeScript_Value::Number(Gateway_Count as f64),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandSource",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("Route")),
				TypeScript_Type::Literal(String::from("Extension")),
				TypeScript_Type::Literal(String::from("ExtHostAPI")),
				TypeScript_Type::Literal(String::from("Workbench")),
				TypeScript_Type::Literal(String::from("Reference")),
			]),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandOwner",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("StockRenderer")),
				TypeScript_Type::Literal(String::from("Mountain")),
				TypeScript_Type::Literal(String::from("ExtHost")),
				TypeScript_Type::Literal(String::from("Disabled")),
			]),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandDispatch",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("Native")),
				TypeScript_Type::Literal(String::from("Relay")),
				TypeScript_Type::Literal(String::from("ForwardRenderer")),
				TypeScript_Type::Literal(String::from("AwaitedRenderer")),
				TypeScript_Type::Literal(String::from("ExtHostProxy")),
				TypeScript_Type::Literal(String::from("Disabled")),
				TypeScript_Type::Literal(String::from("Discard")),
			]),
		),
		TypeScript_Section::Type_Alias(
			"ContributionCommandReply",
			true,
			TypeScript_Type::Union(vec![
				TypeScript_Type::Literal(String::from("None")),
				TypeScript_Type::Literal(String::from("Reply")),
			]),
		),
		TypeScript_Interface::Fn(
			"ContributionCommand",
			&[
				("ID", "string", false),
				("Side", "string", false),
				("Source", "ContributionCommandSource", false),
				("Owner", "ContributionCommandOwner", false),
				("Dispatch", "ContributionCommandDispatch", false),
				("Reply", "ContributionCommandReply", false),
				("Handler_Key", "string", false),
				("Arguments", "string", false),
				("Routed", "boolean", false),
				("Capability", "string", false),
				("State", "string", false),
				("Reason", "string", false),
			],
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_COMMANDS",
			true,
			None,
			Some("readonly ContributionCommand[]"),
			TypeScript_Value::Array(Command_Rows),
		),
		Command_Of,
		TypeScript_Interface::Fn(
			"ContributionSection",
			&[
				("Name", "string", false),
				("Route", r#""Typed" | "Stock" | "Unknown""#, false),
				("Extensions", "number", false),
				("Count", "number", false),
				("Entries", "number", false),
			],
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_SECTIONS",
			true,
			None,
			Some("readonly ContributionSection[]"),
			TypeScript_Value::Array(Section_Rows),
		),
		TypeScript_Interface::Fn(
			"ContributionKeybinding",
			&[
				("Command", "string", false),
				("Key", "string", false),
				("When", "string", false),
				("Platform", "string", false),
				("Owner", "string", false),
			],
		),
		TypeScript_Section::Const(
			"CONTRIBUTION_KEYBINDINGS",
			true,
			None,
			Some("readonly ContributionKeybinding[]"),
			TypeScript_Value::Array(Keybinding_Rows),
		),
	];

	let Body = TypeScript_Module::Fn(Sections)
		.expect("contribution registry renders one TypeScript module");

	format!("{}\n{}", Header::Fn("TypeScript", Model), Body)
}

use Syntactic::TypeScript::{
	Emit::{Module as TypeScript_Module, Section as TypeScript_Section},
	Model::{
		Type::TypeScriptModelEnum as TypeScript_Type,
		Value::ModelValueEnum as TypeScript_Value,
	},
};

use super::{
	super::{Constant, Model},
	Header,
	TypeScript_Interface,
	TypeScript_String,
};
