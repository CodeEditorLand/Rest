//! # Test::Build::Extension::Syntax::Has_Strict_Directive: whether Text begins with a use strict directive
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: the first non-empty line after BOM and whitespace is `"use strict";` or `'use strict';`.
//!
//! ## Limits
//!
//! - The directive must be the first statement, not after a comment.

/// Whether `Text` begins with a `"use strict"` / `'use strict'` directive.
///
/// Rolldown's CommonJS output for these extension modules does not emit the
/// directive, while upstream `tsc` does. The web extension host evaluates the
/// CommonJS test module body with `new Function("module", "exports",
/// "require", source)`; without the directive the body is sloppy mode and
/// assignments that upstream tests expect to throw silently no-op.
pub fn Fn(Text: &str) -> bool {
	let First = Text
		.trim_start_matches('\u{feff}')
		.trim_start()
		.lines()
		.next()
		.unwrap_or("")
		.trim();

	First == "\"use strict\";" || First == "'use strict';"
}
