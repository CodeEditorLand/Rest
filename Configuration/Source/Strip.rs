//! # Strip: two removals that must not damage the surrounding source
//!
//! ## Contract
//!
//! - `CSS(<Text>, <FilePath>) -> Result<Option<String>, Vec<String>>`: rewrites
//!   every side-effect `.css` import into a runtime `window._LOAD_CSS_WORKER`
//!   call through the shared `CSS_Import` helper, computed from the import
//!   declaration's span of the program parsed through
//!   `Syntactic::TypeScript::Parse::File::Fn`; `Ok(None)` when there is no such
//!   import.
//! - `CSSInline(<Text>, <FilePath>, <Read>) -> Result<Option<String>,
//!   Vec<String>>`: the same rewrite, but inserts the stylesheet text inline as
//!   a `<style>` element when `<Read>` returns it, and falls back to the loader
//!   call when it returns `None`. A relative `url(...)` in the stylesheet is
//!   rebased to the compiled tree's application directory before insertion: a
//!   `<style>` element resolves relative URLs against the document, not the
//!   sheet's original directory.
//! - `SourceMap(<Text>, <MapExists>) -> Option<String>`: removes a trailing
//!   `//# sourceMappingURL=` or `//@ sourceMappingURL=` line when `<MapExists>`
//!   is false; `None` when the comment is absent or the map exists.
//! - `MUST` leave an import with bindings alone (mechanism: the empty
//!   `specifiers` match; `CSS` and `CSSInline` share one parse/rewrite helper
//!   (`CSS_Import`), differing only in the replacement text).
//! - `MUST` return the parse diagnostics when the text has errors (mechanism:
//!   `Result<_, Vec<String>>`).
//! - `MUST NOT` re-read its own output: the edit is computed from the source it
//!   was parsed from and applied by `Patch::Fn::Fn`, which verifies the bytes
//!   at the span (mechanism: `Patch::Edit::Expected`).
//! - Refuses a span outside the source as `Err`, and a refused patch as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `SourceMap` is line-based: a comment is not a node, so only a trailing
//!   line beginning with the two spellings is recognised.
//! - `CSS` and `CSSInline` inspect top-level import declarations only; an
//!   import inside a block is not seen.
//! - `CSSInline` embeds the stylesheet as a double-quoted JavaScript string
//!   literal rendered by `Syntactic::TypeScript::Emit::String::Fn` (OXC string
//!   codegen), so every character OXC escapes is escaped.
//! - `CSSInline` rebases relative `url(...)` references only when the module
//!   path names a compiled tree module (`vs/...` under an `out/` root) and the
//!   stylesheet contains a `url(`; other stylesheets keep their text verbatim.
//!
//! Because: both were regular expressions over emitted JavaScript, which had to
//! guess that a quoted `.css` string was an import and not a string in a call.

pub mod CSS;

pub(crate) mod CSS_Import;

pub mod SourceMap;

pub mod CSSInline;

pub mod Loader_Program;

pub mod Inline_Style_Program;
