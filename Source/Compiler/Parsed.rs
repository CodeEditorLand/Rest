//! # Compiler::Parsed: one parsed file and the memory that owns it
//!
//! ## What this is
//!
//! The AST a parse produced, the allocator its nodes live in, the errors
//! the parser collected, and the path it came from.
//!
//! ## Why it exists
//!
//! OXC's AST borrows from its allocator, and the borrow has to end when
//! both are dropped. Holding the two in one value is what makes that
//! possible: the caller borrows the program, never moves it, and the pair
//! dies together.
//!
//! ## What it refuses
//!
//! - A program without its allocator: the two fields are one value, so the
//!   AST cannot be carried past the memory it points into.
//! - A moved program: `Compiler::Struct::Compile` borrows `Program`
//!   mutably; moving it out is the bug this shape exists to prevent.
//!
//! ## Safety
//!
//! `Program` carries a `'static` lifetime through the transmute in
//! `Parse::Fn`. That is sound only because `Struct` owns the allocator the
//! program was built in, and both are dropped together.

use oxc_allocator::Allocator;

/// One parsed file: the AST and the allocator that owns it.
pub struct Struct {
	/// The parsed program.
	pub Program:oxc_ast::ast::Program<'static>,

	/// The allocator the program's nodes live in.
	pub Allocator:Allocator,

	/// Parser errors. Empty on success.
	pub Errors:Vec<String>,

	/// The path the source came from.
	pub Path:String,
}
