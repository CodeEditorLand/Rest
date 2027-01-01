//! # Mangle: short names for class-private members (`#name`)
//!
//! ## Contract
//!
//! - `Fn::Fn(<Text>) -> Result<Option<String>, Vec<String>>`: renames every
//!   distinct `#private` class member name in one emitted JavaScript module to
//!   a short name (`#a`, `#b`, ...), consistently across declarations, reads,
//!   writes, `in` checks and accessors; `Ok(None)` when the module declares no
//!   `#private` name.
//! - `MUST` map distinct original names to distinct short names in the same
//!   module (mechanism: one `BBTreeMap<String, String>` filled once per module
//!   and applied to every span).
//! - `MUST` apply all edits through `Patch::Fn::Fn`, so a drifted span refuses
//!   the whole rename instead of half-applying it (mechanism:
//!   `Patch::Edit::EditContextEdit` with `Expected`).
//! - `MUST` skip a candidate short name that is a reserved word (mechanism:
//!   `Reserved::Const` check in `Short::Fn`).
//! - Refuses parse diagnostics and patch refusals as `Err`, never a half edit
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Renames `#private` names only; TypeScript `private` members (erased by the
//!   transformer before this pass) and ordinary `_`-prefixed properties are not
//!   renamed yet.
//! - Source maps are not rewritten for the renamed spans; a mangled module's
//!   map points at the pre-mangle column offsets.
//! - A mangled name's scope is the module text: the same original name in two
//!   classes of one module gets one short name (still distinct private scopes,
//!   so semantics hold).
//!
//! Because: emitted modules carry `#private` implementation names that no
//! consumer can see, and a release build should not ship them in readable
//! form; a span-verified AST pass is the one place that can rename them
//! without guessing at text.

/// Names a short identifier must not take.
pub mod Reserved;

/// Collect every distinct `#private` name in declaration order.
pub mod Collector;

/// One candidate short name for an index.
pub mod Short;

/// Rename every distinct `#private` name in one emitted module.
pub mod Fn;
