//! # Test::StaticBlock: `this` inside the block, the name inside a function
//!
//! ## What this is
//!
//! `StaticBlock::Fn` over a class whose static block refers to itself, a
//! reference inside a nested function, an arrow function, and a class with no
//! static block.
//!
//! ## Why it exists
//!
//! The hand-written analysis this replaces tracked scopes to answer one
//! question: does `this` mean the class here? The tests pin both answers -
//! rewritten at the block level, left alone inside a nested function, and
//! still rewritten inside an arrow, which inherits `this`.
//!
//! ## What it refuses
//!
//! - A rewrite that changes a nested function's receiver: the body is compared.
//! - An arrow function treated as a receiver boundary.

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

#[test]
fn ClassWithoutStaticBlockIsAbsent() {
	assert_eq!(
		StaticBlock::Fn("class A { method() { return A; } }\n")
			.expect("the module parses"),
		StaticBlock::Outcome::Absent
	);
}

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
