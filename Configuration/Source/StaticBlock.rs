//! # StaticBlock: the class's own name, inside its static block
//!
//! ## Contract
//!
//! - `Marker::Const: &str`: the comment `/* __LAND_STATIC_BLOCK_SELF_REF__ */`
//!   prepended to a rewritten module.
//! - `Outcome::StaticBlockOutcomeEnum`: what one rewrite did -
//!   `Rewritten(<Text>)`, `AlreadyPresent` or `Absent`.
//! - `Fn::Fn(<Text>) -> Result<Outcome::StaticBlockOutcomeEnum, Vec<String>>`:
//!   parses `<Text>` with OXC, resolves each identifier inside a class's static
//!   block to the class's own symbol, and replaces a reference to the class
//!   with `this`.
//! - `MUST NOT` rewrite a reference inside a nested non-arrow function: there
//!   `this` is that function's receiver (mechanism: `Refs::ImplVisit` does not
//!   descend).
//! - `MUST` rewrite a reference inside an arrow function: an arrow inherits the
//!   enclosing `this` (mechanism: only `Function` nodes stop descent).
//! - `MUST NOT` rewrite a second time: a text already carrying `Marker::Const`
//!   answers `AlreadyPresent` (mechanism: `Text.contains(Marker)`).
//! - Refuses a parse error as `Err`, and a reference span outside the source as
//!   `Err` (mechanism: `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Scans top-level `ClassDeclaration` statements and named exported class
//!   declarations; a class expression or a nested class is not visited.
//! - A reference is matched by resolved symbol, so a binding that shadows the
//!   class name is not the class.
//! - Does not rewrite `super` or `new.target`; only the class name becomes
//!   `this`.
//!
//! Cohesive mechanism: `Marker`, `Outcome` and `Fn` are one rewrite - the
//! marker is the idempotence evidence `Fn::Fn` tests, and
//! `Outcome::StaticBlockOutcomeEnum` is its result.
//!
//! Implementation detail: `Refs::StaticBlockRefs` collects the reference spans,
//! and `Shadowed::Fn` is a lexical shadowing check that `Fn::Fn` does not
//! consult.

/// The marker the rewritten module carries at its head.
pub mod Marker;

/// What one rewrite did.
pub mod Outcome;

/// Collects the spans of class-name references inside one static block.
pub mod Refs;

/// The names the block itself declares.
pub mod Shadowed;

/// Rewrite the class's self-references inside its static blocks.
pub mod Fn;
