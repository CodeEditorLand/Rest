//! # Test::StaticBlock: `this` inside the block, the name inside a function
//!
//! ## Contract
//!
//! - Suite over `StaticBlock::Fn(<Text>) -> Result<Outcome, Vec<String>>`: a
//!   class-name reference at the block level becomes `this` under the marker, a
//!   reference inside a nested function keeps its receiver, an arrow function
//!   inherits `this`, a class with no static block is `Absent`, a second run is
//!   `AlreadyPresent`, and a parse error is `Err`.
//! - `MUST` leave a reference shadowed by a block-local binding untouched
//!   (mechanism: symbol resolution; the outcome is `Absent`).
//!
//! ## Limits
//!
//! - Uses small synthetic classes only; no real module is rewritten.
//! - Does not test a class expression, a nested class or `super`.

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

use Rest::StaticBlock;

/// The class name inside its static block becomes `this` under the marker.
#[test]
fn ClassNameBecomesThisInTheBlock() {
	let Outcome = StaticBlock::Fn(
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	)
	.expect("the module parses");

	let Text = match Outcome {
		StaticBlock::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(StaticBlock::Marker));

	assert!(Text.contains("        this.start();"));

	assert!(!Text.contains("        A.start();"));
}

/// A nested function keeps the class name while the block-level reference
/// becomes `this`.
#[test]
fn NestedFunctionKeepsItsReceiver() {
	let Code = concat!(
		"class A {\n",
		"    static {\n",
		"        function inner() { return A.x; }\n",
		"        A.y();\n",
		"    }\n",
		"}\n",
	);

	let Outcome = StaticBlock::Fn(Code).expect("the module parses");

	match Outcome {
		StaticBlock::Outcome::Rewritten(Each) => {
			assert!(Each.contains("function inner() { return A.x; }"));

			assert!(Each.contains("        this.y();"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

/// An arrow function inside the block gets `this`, because it inherits it.
#[test]
fn ArrowFunctionInheritsThis() {
	let Code = concat!(
		"class A {\n",
		"    static {\n",
		"        const read = () => A.value;\n",
		"    }\n",
		"}\n",
	);

	let Outcome = StaticBlock::Fn(Code).expect("the module parses");

	match Outcome {
		StaticBlock::Outcome::Rewritten(Each) => {
			assert!(Each.contains("() => this.value"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

/// A class with no static block is `Absent`.
#[test]
fn ClassWithoutStaticBlockIsAbsent() {
	assert_eq!(
		StaticBlock::Fn("class A { method() { return A; } }\n")
			.expect("the module parses"),
		StaticBlock::Outcome::Absent
	);
}

/// A second run over the marked text is `AlreadyPresent`.
#[test]
fn SecondRunIsAlreadyPresent() {
	let First = match StaticBlock::Fn(
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	)
	.expect("the module parses")
	{
		StaticBlock::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		StaticBlock::Fn(&First).expect("the module parses"),
		StaticBlock::Outcome::AlreadyPresent
	);
}

/// A parse error is returned as `Err`.
#[test]
fn ParseErrorIsRefused() {
	assert!(StaticBlock::Fn("class A { static {").is_err());
}

/// A binding the block declares shadows the class name.
#[test]
fn LocalBindingShadowsTheClassName() {
	let Code = concat!(
		"class Example {\n",
		"    static {\n",
		"        const Example = 7;\n",
		"        consume(Example);\n",
		"    }\n",
		"}\n",
	);

	match StaticBlock::Fn(Code).expect("the module parses") {
		StaticBlock::Outcome::Absent => {},

		StaticBlock::Outcome::Rewritten(Each) => {
			panic!("the shadowed reference must not become `this`: {}", Each);
		},

		Other => {
			panic!("unexpected {:?}", Other);
		},
	}
}
