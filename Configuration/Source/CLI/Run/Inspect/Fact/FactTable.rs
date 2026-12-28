//! # CLI::Run::Inspect::FactTable: which fact tables a scan writes, and where
//!
//! ## Contract
//!
//! - Declares the leaves: `Product` (the tables the server product owns),
//!   `Mine` (the five mined tables the `facts` verb owns) and `Tree` (the two
//!   scan tables without typed store tables yet, `promptLocations` and
//!   `constants`, plus the staged scan coverage metadata; every store-backed
//!   scanned table is a redb row published by `Product` and `Mine`).
//! - `MUST` report every write through `Record`, which prints `not written:
//!   {why}` on failure (mechanism: `Product::Fn`/`Mine::Fn`).
//! - `MUST` dedup merged rows by id (mechanism: `Product::Fn`).
//!
//! ## Limits
//!
//! - It does not merge `mined` claims; `Fact::Fn` owns that merge.
//! - Read failures on merge inputs fall back to an empty row set (`Default`).
//!
//! Schema index: `FactTable` declares its child modules.

pub mod Mine;

pub mod Product;

pub mod Tree;
