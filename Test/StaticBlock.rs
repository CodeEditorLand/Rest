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

#[path = "StaticBlock/ClassNameBecomesThisInTheBlock.rs"]
pub mod ClassNameBecomesThisInTheBlock;
#[path = "StaticBlock/NestedFunctionKeepsItsReceiver.rs"]
pub mod NestedFunctionKeepsItsReceiver;
#[path = "StaticBlock/ArrowFunctionInheritsThis.rs"]
pub mod ArrowFunctionInheritsThis;
#[path = "StaticBlock/ClassWithoutStaticBlockIsAbsent.rs"]
pub mod ClassWithoutStaticBlockIsAbsent;
#[path = "StaticBlock/SecondRunIsAlreadyPresent.rs"]
pub mod SecondRunIsAlreadyPresent;
#[path = "StaticBlock/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;
#[path = "StaticBlock/LocalBindingShadowsTheClassName.rs"]
pub mod LocalBindingShadowsTheClassName;
#[path = "StaticBlock/ExportedClassNameBecomesThisInTheBlock.rs"]
pub mod ExportedClassNameBecomesThisInTheBlock;
