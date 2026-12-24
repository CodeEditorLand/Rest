//! # Model::Fact: read one fact table from the store or the generated tree
//!
//! ## Contract
//!
//! - `Read<T>(Name, Store, From_Store)`: when `Store` (`Knowledge.redb`)
//!   exists, reads the rows through `From_Store` (the store reader); when the
//!   store file is absent, reads `Generated/Fact/<Name>.json` (written by
//!   `Server::Fact` via `FactTable::Tree`, R17) into `Vec<T>`.
//! - `MUST` return an empty row set when the generated file is missing.
//!
//! ## Limits
//!
//! - The generated tree is read relative to the process working directory
//!   (`Element/Rest`), matching where `Server::Fact` writes it.
//! - A malformed generated file is an error naming the table; it is never
//!   silently read as empty.

pub mod Legacy;

pub mod Read;
