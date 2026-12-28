//! # Model::Fact: read one typed fact table from the shared store
//!
//! ## Contract
//!
//! - `Read<T>(Name, Store, From_Store)`: reads the rows through `From_Store`
//!   (the typed `Store` family reader) from `Knowledge.redb`. There is no
//!   generated JSON table fallback.
//! - Refuses the store reader's error with the table name in the message
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A missing store is an error from the reader; callers that choose a default
//!   collapse it to an empty row set themselves.

pub mod Legacy;

pub mod Read;
