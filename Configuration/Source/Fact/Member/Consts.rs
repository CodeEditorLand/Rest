//! # Fact::Member::Consts: the all-caps string constants the source declares
//!
//! ## Contract
//!
//! - `From(&Program) -> Vec<(String, String)>`: every `const NAME = 'literal'`
//!   declarator whose name is all-caps (`A-Z`, `0-9`, `_`) or shaped (`ipc*`,
//!   `*Channel`, `*ChannelName`, `*Id`) and whose initializer is a string
//!   literal (or a `TSAs` string literal), as `(NAME, value)` pairs in
//!   declaration order.
//! - `Scan(&[(&Path, &str)]) -> BBTreeMap<String, String>`: builds the
//!   cross-file constant table over candidate files' already-read text, parsing
//!   only text that mentions `const ` and a quoted string; a later file wins on
//!   the same key.
//! - Refuses a non-string initializer or an unshaped name by skipping it
//!   (mechanism: `match`/`continue`).
//! - Refuses an unparseable file in `Scan` by contributing nothing.
//!
//! ## Limits
//!
//! - Only shaped names are collected: a camelCase string constant shared across
//!   files that is neither all-caps nor channel-shaped is not in the table (a
//!   generic name like `ID` would collide across files).
//! - No constant evaluation (template literals, concatenation, imports).
//! - A file that qualifies is parsed here and again by `Collect::Fn` (the same
//!   barrier as `Fact::Member::Enums`).
//!
//! Cohesive mechanism: `Collector`, `From` and `Scan` are one constant visitor
//! - `From` reads one program through the visitor and `Scan` builds the
//! cross-file table from it.
//!
//! Because: channel ids and other keys are often declared as an exported
//! `const FOO_CHANNEL_NAME = 'foo'` in one module and used as a bare
//! identifier in another; the per-file matcher cannot resolve an imported
//! constant on its own.

pub mod Collector;

pub mod From;

pub mod Scan;
