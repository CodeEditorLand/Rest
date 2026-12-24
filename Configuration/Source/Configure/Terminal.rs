//! # Configure::Terminal: flip one schema default, selected by its id string
//!
//! ## Contract
//!
//! - `Marker`: the marker a rewritten terminal-configuration module carries.
//! - `Property`: `terminal.integrated.gpuAcceleration`, the setting this
//!   operation flips.
//! - `Default(<Text>, <Name>, <From>, <To>, <Stamp>) -> Result<Option<String>,
//!   Vec<String>>`: finds the `default: '<From>'` member inside the object
//!   property whose key is `<Name>` and replaces it with `'<To>'`, prepending
//!   `<Stamp>`.
//! - `MUST NOT` rewrite twice: a text already containing `<Stamp>` answers
//!   `Ok(None)` (mechanism: `Text.contains`).
//! - Refuses a missing property or default with `Ok(None)`, and parse or patch
//!   errors with `Err` (mechanism: `Result`/`Option`).
//!
//! ## Limits
//!
//! - The default must be a string literal equal to `<From>`; any other value
//!   answers `Ok(None)`.
//! - Only a static string literal key for `<Name>` and a static `default`
//!   identifier are recognised.
//!
//! Because: the default is found by walking the property's syntax tree, so a
//! reformatted schema or the id inside a comment cannot cause a false patch.

pub mod Default;

pub mod Default_From;

pub mod Default_To;

pub mod Finder;

pub mod Marker;

pub mod Property;
