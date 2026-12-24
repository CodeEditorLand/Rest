//! # Rest::Export: Rest's custom export dialect
//!
//! ## Contract
//!
//! - `DIALECT::Const`: `rest.schema@0.1|schema,protocol`, the dialect Rest owns
//!   for its Schema and Protocol exports beyond the Assembly capabilities.
//! - `EXPORTS::Const`: the payload contracts for `schema` and `protocol`, in
//!   the Exchange `operation|inputs|outputs|requires|provides` grammar.
//! - `MUST` keep the value parseable by
//!   `Composite::Vocabulary::Dialect::Dialect::Parse::Fn`.
//!
//! ## Limits
//!
//! - Declaration only: Exchange scans these constants from source; they are not
//!   a runtime registry.

/// Rest's custom export dialect.
pub mod DIALECT;

/// Rest's custom export payloads.
pub mod EXPORTS;
