//! # Test::Configure: the option is selected by name, not by position
//!
//! ## What this is
//!
//! `Configure::EditContext::Fn` over a synthetic registration: the flip, the
//! marker, the second run, a different option name, an already-false default
//! and a non-boolean default.
//!
//! ## Why it exists
//!
//! The transform this replaces matched the emitted text around the
//! registration, so an id renumbering or a reformat silently skipped it.
//! `OtherOptionIsNotFlipped` is the boundary that a text match cannot state.
//!
//! ## What it refuses
//!
//! - A shape-only assertion: the flipped argument and the marker are both
//!   compared in the output text.
//! - A non-boolean default that gets overwritten: it must be an error.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Rest::Configure;

/// A registration shaped like `editorOptions.js`.
const Source:&str = concat!(
	"register(new EditorBooleanOption(\n",
	"    44,\n",
	"    'editContext',\n",
	"    true,\n",
	"    { description: 'x' }\n",
	"));\n",
);

#[test]
fn DefaultIsFlipped() {
	let Outcome = Configure::EditContext::Fn(Source, "editorOptions.js")
		.expect("the module parses")
		.expect("the option is present");

	assert!(Outcome.starts_with(Configure::EditContext::Marker));

	assert!(Outcome.contains("    'editContext',\n    false,"));

	assert!(!Outcome.contains("    true,"));
}

#[test]
fn SecondRunIsUnchanged() {
	let First = Configure::EditContext::Fn(Source, "editorOptions.js")
		.expect("the module parses")
		.expect("the option is present");

	assert_eq!(
		Configure::EditContext::Fn(&First, "editorOptions.js"),
		Ok(None)
	);
}

#[test]
fn OtherOptionIsNotFlipped() {
	let Other = Source.replace("'editContext'", "'otherOption'");

	assert_eq!(
		Configure::EditContext::Fn(&Other, "editorOptions.js"),
		Ok(None)
	);
}

#[test]
fn AlreadyFalseIsUnchanged() {
	let Already = Source.replace("    true,", "    false,");

	assert_eq!(
		Configure::EditContext::Fn(&Already, "editorOptions.js"),
		Ok(None)
	);
}

#[test]
fn NonBooleanDefaultIsRefused() {
	let Odd = Source.replace("    true,", "    maybe,");

	let Outcome = Configure::EditContext::Fn(&Odd, "editorOptions.js");

	assert!(Outcome.is_err(), "a non-boolean default is not overwritten");
}

#[test]
fn ParseErrorIsRefused() {
	assert!(
		Configure::EditContext::Fn("register(new ", "editorOptions.js")
			.is_err()
	);
}

/// A schema object shaped like `terminalConfiguration.js`: the setting id is
/// the property key and `default` is a member of its value.
const Schema:&str = concat!(
	"export const TerminalConfiguration = {\n",
	"    properties: {\n",
	"        'terminal.integrated.gpuAcceleration': {\n",
	"            type: 'string',\n",
	"            default: 'auto',\n",
	"        },\n",
	"    },\n",
	"};\n",
);

#[test]
fn SchemaDefaultIsFlipped() {
	let Outcome = Configure::Terminal::Default(
		Schema,
		Configure::Terminal::Property,
		"auto",
		"off",
		Configure::Terminal::Marker,
	)
	.expect("the module parses")
	.expect("the property is present");

	assert!(Outcome.starts_with(Configure::Terminal::Marker));

	assert!(Outcome.contains("default: 'off'"));
}

#[test]
fn SchemaDefaultSecondRunIsUnchanged() {
	let First = Configure::Terminal::Default(
		Schema,
		Configure::Terminal::Property,
		"auto",
		"off",
		Configure::Terminal::Marker,
	)
	.expect("the module parses")
	.expect("the property is present");

	assert_eq!(
		Configure::Terminal::Default(
			&First,
			Configure::Terminal::Property,
			"auto",
			"off",
			Configure::Terminal::Marker,
		)
		.expect("the module parses"),
		None
	);
}

#[test]
fn UnknownPropertyIsUnchanged() {
	assert_eq!(
		Configure::Terminal::Default(
			Schema,
			"terminal.integrated.other",
			"auto",
			"off",
			Configure::Terminal::Marker,
		)
		.expect("the module parses"),
		None
	);
}

#[test]
fn MissingDefaultIsUnchanged() {
	assert_eq!(
		Configure::Terminal::Default(
			"export const C = { 'terminal.integrated.gpuAcceleration': { \
			 type: 'string' } };\n",
			Configure::Terminal::Property,
			"auto",
			"off",
			Configure::Terminal::Marker,
		)
		.expect("the module parses"),
		None
	);
}
