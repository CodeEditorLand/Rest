//! # Fact::Scan::Cache::Store: record paths, reads, atomic writes and pruning
//!
//! ## Contract
//!
//! - `Path::Fn(<Config>, <Key>)`: `<Dir>/records/<first two key
//!   chars>/<Key>.json`.
//! - `Read::Fn(<Config>, <Key>) -> Option<Record::Struct>`: reads and decodes
//!   one record; a missing, unreadable or undecodable record is `None`.
//! - `Write::Fn(<Config>, <Record>) -> Result<bool, String>`: writes the
//!   record's JSON through a unique temporary sibling and a rename; `Ok(true)`
//!   when this call created the record, `Ok(false)` when it already existed.
//! - `Prune::Fn(<Config>) -> Result<usize, String>`: removes abandoned
//!   temporary files older than one hour, then, when `Max_Bytes > 0` and the
//!   records exceed the budget, removes the oldest records until the total
//!   fits; returns the number of files removed.
//!
//! ## Limits
//!
//! - No lock: records are immutable content-addressed JSON; an existing record
//!   is never replaced, so a concurrent writer stores the same bytes.
//! - Pruning is best effort per file and never fails the scan.
//! - No fsync; a lost record only costs one recomputation.

pub mod Path;

pub mod Prune;

pub mod Read;

pub mod Write;
