//! # Fact::Scan::Cache::Store: thin Rest facades over `Hosted::FactScan::Store`
//!
//! ## Contract
//!
//! - `Path::Fn(<Config>, <Key>)`: `<Directory>/records/<first two key
//!   chars>/<Key>.json` (shared `Hosted::FactScan::Store::Path`).
//! - `Read::Fn(<Config>, <Key>) -> Option<Record::Struct>`: reads and decodes
//!   one record; a missing, unreadable or undecodable record is `None` (shared
//!   `Hosted::FactScan::Store::Read`).
//! - `Write::Fn(<Config>, <Record>) -> Result<bool, String>`: writes the
//!   record's JSON through a unique temporary sibling and a rename; `Ok(true)`
//!   when this call created or healed the record, `Ok(false)` when the exact
//!   bytes already existed (shared `Hosted::FactScan::Store::Write`).
//! - `Prune::Fn(<Config>, <Clock>) -> Result<usize, String>`: shared
//!   `Hosted::FactScan::Store::Prune` — removes abandoned temporary files older
//!   than one hour, then, when `Max_Bytes > 0` and the records exceed the
//!   budget, removes the oldest records until the total fits; returns the
//!   number of files removed. Holds the shared cache lock while pruning; file
//!   ages and lock timing come from the injected `Hosted::Time::Clock`.
//! - `Clear`: re-exported shared `Hosted::FactScan::Store::Clear`.
//!
//! ## Limits
//!
//! - Record reads and writes are lock-free: records are immutable
//!   content-addressed JSON; an existing record is never replaced, so a
//!   concurrent writer stores the same bytes.
//! - Pruning is best effort per file and never fails the scan; lock refusal is
//!   reported as an error the caller counts as a cache error.
//! - No fsync; a lost record only costs one recomputation.

pub mod Path;

pub mod Prune;

pub mod Read;

pub mod Write;

pub use Hosted::FactScan::Store::Clear;
