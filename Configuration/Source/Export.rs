//! # Rest::Export: Rest's custom export dialect
//!
//! ## Contract
//!
//! - `DIALECT`: `rest.schema@0.1|schema,protocol`, the dialect Rest owns for
//!   its Schema and Protocol exports beyond the Assembly capabilities.
//! - `EXPORTS`: the payload contracts for `schema` and `protocol`, in the
//!   Exchange `operation|inputs|outputs|requires|provides` grammar.
//! - `MUST` keep the value parseable by `Composite::Dialect::Parse`.
//!
//! ## Limits
//!
//! - Declaration only: Exchange scans these constants from source; they are not
//!   a runtime registry.

/// Rest's custom export dialect.
pub const DIALECT:&str = "rest.schema@0.1|schema,protocol";

/// Rest's custom export payloads.
pub const EXPORTS:&str = "schema|rest.request|rest.schema|filesystem|rest-schema;protocol|rest.schema|rest.protocol|filesystem|rest-protocol";
