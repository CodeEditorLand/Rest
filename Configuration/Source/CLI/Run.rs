//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the module that owns it; `None` dispatches the declared default `Walk`
//!   verb with `Verb::DefaultRoot`, `Verb::DefaultPattern`,
//!   `Verb::DefaultExclude`, `Verb::DefaultOutput` and `Parallel` off.
//! - `MUST` cover every `CLI::Parser::Verb::ParserVerbEnum` variant with a named arm
//!   (mechanism: exhaustive `match`).
//! - `MUST` dispatch `Compile` and `Watch` through `Run::Options::Fn` so both
//!   verbs honour the same compiler flags.
//! - Refuses a verb error by returning it; the default walk's `Parallel` error
//!   is mapped to an `anyhow::Error` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; the `CLI::Run` modules do.
//! - The default walk's `Sequential` result is not returned as an error.
//!
//! Because: an exhaustive `match` over `CLI::Parser::Verb::ParserVerbEnum` means a new
//! verb cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Walk` is a private helper used by the `Walk` arm
//! and the `None` arm alone.

pub mod Build;

pub mod Completions;

pub mod Fn;

pub mod Inspect;

pub mod Options;

pub mod Service;

pub mod Walk;
