//! # Configure::EditContext: flip a registered boolean option's default by name
//!
//! ## Contract
//!
//! - `Marker`: the text prepended to a rewritten module.
//! - `Property`: `editContext`, the option this operation flips.
//! - `Fn(<Text>, <FilePath>) -> Result<Option<String>, Vec<String>>`: flips the
//!   `editContext` default and prefixes diagnostics with `<FilePath>`.
//! - `Flip(<Text>, <Name>) -> Result<Option<String>, Vec<String>>`: finds the
//!   first `new EditorBooleanOption(<id>, '<Name>', <default>, ...)` and
//!   replaces the default argument with `false`, prepending `Marker`.
//! - `MUST NOT` rewrite twice: a module already containing `Marker` answers
//!   `Ok(None)` (mechanism: `Text.contains`).
//! - Refuses a registration whose name is absent or a default already `false`
//!   with `Ok(None)`, a non-boolean-literal default with `Err`, and parse or
//!   patch errors with `Err` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Only the first matching registration is flipped; later matches in the same
//!   text are left unchanged.
//! - Only a `new EditorBooleanOption(...)` whose second argument is a string
//!   literal is recognised.
//! - `Flip` has no path and parses the text as TypeScript (`SourceType::ts()`).
//!
//! Because: the option name is the stable part of the registration; selecting
//! on it survives an upstream id renumbering and reports a moved registration
//! as absent.
//!
//! Implementation detail: `Collector` and its `Visit` impl are used only by
//! `Flip`; they collect every `EditorBooleanOption` construction wherever it
//! sits and record the default argument's span.

pub mod Collector;

pub mod Edit;

pub mod Flip;

pub mod Fn;

pub mod Marker;

pub mod Property;
