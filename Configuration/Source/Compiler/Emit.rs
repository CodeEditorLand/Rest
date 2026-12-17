//! # Compiler::Emit: the emitted text, and the map that belongs to it
//!
//! ## What this is
//!
//! The text half of the compile, after OXC has produced the code: append the
//! `//# sourceMappingURL=` comment when a map was produced, then inline the
//! runtime helpers the emitter imported.
//!
//! ## Why it exists
//!
//! `Compiler::Struct::Compile` did four jobs in one function - generate, edit
//! the text, write the files, account the totals. Splitting the text edit out
//! keeps the compile method about the pipeline and makes the rule "a map file
//! nobody references is dead weight, and a comment pointing at no file is a
//! lie" readable on its own.
//!
//! ## What it refuses
//!
//! - A comment without a map: the comment is appended only when `Map` is
//!   `Some`, so the emitted module never names a file that was not written.
//! - A runtime import nobody provides: the emitter imports its helpers from
//!   `@oxc-project/runtime`, absent from every `node_modules` here; each import
//!   statement is replaced by the helper's own definition, so the emitted
//!   module carries what it uses and depends on nothing at runtime.
//! - A second rewrite: the comment is appended before the inlining, so the
//!   trailing comment stays the last line.

use std::path::Path;

/// The emitted module and its map, when one was produced.
pub struct Struct {
	/// The JavaScript text, ready to write.
	pub Code:String,

	/// The source map JSON, when the generator produced one.
	pub Map:Option<String>,
}

/// Finish the emitted text: map comment, then the inlined runtime.
pub fn Fn(Code:String, Map:Option<String>, Output:&Path) -> Struct {
	let Code = match &Map {
		// The comment is what makes the map discoverable at runtime; a map
		// file nobody references is dead weight.
		Some(_) => {
			format!(
				"{}\n//# sourceMappingURL={}.map\n",
				Code,
				R!(Output
					.file_name()
					.map(|Each| Each.to_string_lossy().to_string())
					|> Default)
			)
		},

		None => Code,
	};

	let Code = crate::Inline::Runtime::Fn(Code);

	Struct { Code, Map }
}
