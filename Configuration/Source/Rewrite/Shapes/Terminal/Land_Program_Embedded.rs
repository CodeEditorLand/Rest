//! # Rewrite::Shapes::Terminal::Land_Program_Embedded: the embedded `Program/Terminal/Body.ts` program: a class wrapper around the method so esbuild parses it; only the method text is spliced

/// The embedded `Program/Terminal/Body.ts` program: a class wrapper around
/// the method so esbuild parses it; only the method text is spliced. Used as
/// the fallback when the live payload directory has no compiled copy.
pub(crate) const Const: &str =
	crate::Rewrite::Shapes::Program::Macro::Program!("Terminal/Body");
