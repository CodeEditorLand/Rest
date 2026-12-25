//! # Configure: flipping a registered option's default, by its name
//!
//! ## Contract
//!
//! - `Selection`: one selected configuration property (`Subject`, `Property`)
//!   and the module path that registers it (`Module`); `Property` and `Module`
//!   are owned text so a store resolver can build them.
//! - `Subject`: the registration shape the selection names - `Boolean` for a
//!   `new EditorBooleanOption(...)` default, `Schema` for a schema property's
//!   string `default`.
//! - `Witness() -> Vec<Selection>`: the declared default selection for
//!   `editContext`. `Server::Product::Resolve` uses it when the store is
//!   missing, unreadable or carries no valid `Configure` Freeze row, so the
//!   flip never depends on the optional Freeze path; a valid `Configure` row
//!   supersedes it.
//! - `Selected(&[Selection], <Module>, <Text>) -> Result<Option<String>,
//!   Vec<String>>`: finds the selection whose `Module` equals `<Module>` or is
//!   a path suffix of it, then dispatches by `Subject` to `EditContext::Flip`
//!   (`Boolean`) or `Terminal::Default` (`Schema`).
//! - `MUST` select by property name, never by a line of source text (mechanism:
//!   `EditContext::Flip` matches the registration's name argument, and
//!   `Terminal::Default` matches the schema property key).
//! - Refuses an unselected module with `Ok(None)`, and returns parse or patch
//!   diagnostics as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only `EditorBooleanOption` registrations (`Boolean`) and schema string
//!   defaults (`Schema`) are flipped; other registration shapes are refused as
//!   unselected.
//! - `Property` and `Module` are owned `String`s so a resolver can build them;
//!   the flip target is fixed by `EditContext::Flip` / `Terminal::Default`, so
//!   a selection carries no desired value, only the property, module and
//!   registration shape.
//! - The module comparison normalises `\` to `/` and accepts a path suffix on a
//!   segment boundary, not an arbitrary substring.
//!
//! Because: a product can flip a default without editing upstream source, and
//! an upstream renumbering or reformat is reported as absent rather than left
//! unpatched.

pub mod EditContext;

pub mod Selected;

pub mod Selection;

pub mod Subject;

pub mod Terminal;

pub mod Witness;
