//! # Helper: the runtime helpers the emitter imports
//!
//! ## What this is
//!
//! The four helper modules OXC emits imports for - `decorate`, `decorateParam`,
//! `decorateMetadata`, `usingCtx` - written into the output tree once per run,
//! under `_oxc_helpers/`.
//!
//! ## Why it exists
//!
//! OXC compiles legacy decorators by calling helper functions and importing
//! them from `@oxc-project/runtime`; its inline mode is `unreachable!` in every
//! available version, and that package exists in no `node_modules` here. So a
//! quarter of the emitted tree imported a module nobody provides.
//!
//! The call convention is not guessed - it is read off the emitter's own
//! output:
//!
//! ```js
//! Service = _decorate([sealed, _decorateParam(0, Inject())], Service);
//! ```
//!
//! A two-argument `_decorate` and a `_decorateParam(index, decorator)` that
//! returns a thunk. Those are the classic TypeScript emit helpers, which is
//! what these implementations are.
//!
//! ## What it refuses
//!
//! - A silent substitution: the modules are written beside the output and the
//!   emitted specifiers are rewritten to point at them, so a missing helper is
//!   a resolution error rather than a silently dead import.
//! - A partial set: all four are written, whether or not a given tree uses
//!   them.

use std::path::Path;

/// The directory the helpers are written into, at the output root.
pub const DIRECTORY:&str = "_oxc_helpers";

/// The helpers the emitter can import.
pub const NAMES:[&str; 4] =
	["decorate", "decorateParam", "decorateMetadata", "usingCtx"];

/// Write every helper module below `Root`.
pub fn Write(Root:&Path) -> std::io::Result<()> {
	let Directory = Root.join(DIRECTORY);

	std::fs::create_dir_all(&Directory)?;

	for (Name, Source) in NAMES.iter().zip(SOURCE.iter()) {
		std::fs::write(Directory.join(format!("{}.js", Name)), Source)?;
	}

	Ok(())
}

/// The specifier a file at `Depth` directories below the root uses to reach a
/// helper.
pub fn Specifier(Depth:usize, Name:&str) -> String {
	format!("{}{}/{}.js", "../".repeat(Depth), DIRECTORY, Name)
}

/// The module name OXC emits, per helper.
pub fn Emitted(Name:&str) -> String {
	format!("@oxc-project/runtime/helpers/{}", Name)
}

/// The helper sources, in the order of `NAMES`.
///
/// Each is a real `.ts` file beside this module, not an inline literal: the
/// helpers are ordinary JavaScript, so they are readable, diffable and editable
/// as source rather than as an escaped string.
const SOURCE:[&str; 4] = [
	include_str!(concat!(env!("OUT_DIR"), "/Helper/decorate.js")),

	include_str!(concat!(env!("OUT_DIR"), "/Helper/decorateParam.js")),

	include_str!(concat!(env!("OUT_DIR"), "/Helper/decorateMetadata.js")),

	include_str!(concat!(env!("OUT_DIR"), "/Helper/usingCtx.js")),
];
