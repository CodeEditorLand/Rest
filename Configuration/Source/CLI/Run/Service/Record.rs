//! # CLI::Run::Service::Record: one way a store table write is reported
//!
//! ## Contract
//!
//! - `Require(&str, Result<usize, String>) -> Result<(), String>`: prints
//!   `<name>\t<n> record(s) written` on success; on failure prints `not
//!   written: {why}` to stderr and returns `Err("<name>: {why}")` so a required
//!   pass can fail its caller.
//! - `Plain(&str, Result<usize, String>)`: prints the same success or failure
//!   line through `Require` and discards the returned error for optional
//!   passes.
//! - `Scoped(&str, Result<usize, String>, usize, usize)`: prints `<name>\t<n>
//!   record(s) written (s scanned, k skipped)` on success, or `not written:
//!   {why}` to stderr on failure.
//! - `MUST NOT` swallow a write failure: the error arm always prints the reason
//!   (mechanism: exhaustive `match` on `Result`).
//!
//! ## Limits
//!
//! - `Plain` and `Scoped` print only and do not return a result to the caller;
//!   `Require` is the only arm that propagates the failure.

pub mod Plain;

pub mod Require;

pub mod Scoped;
