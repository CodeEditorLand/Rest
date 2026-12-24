//! # LibraryRest::Reducer: Rest's own reducers behind `Store::Flow::Reducer::Run`
//!
//! ## Contract
//!
//! - `Scan::Fn(_Store: &Path) -> Result<String, String>`: runs the `Fact`
//!   dispatch and returns the `Rest/Scan` reducer output or an error string.
//! - `Model::Fn(_Store: &Path) -> Result<String, String>`: runs the `Model`
//!   dispatch and returns the `Rest/Model` reducer output or an error string.
//! - `Register::Fn()`: binds `Rest/Scan` and `Rest/Model` to `Scan` and `Model`
//!   in `Store::Flow::Reducer`.
//! - Refuses a verb failure as a successful derivation: returns
//!   `Err(format!("<id> failed: <error>"))` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Ignores the passed store path; both handlers delegate to the CLI dispatch.
//! - `Register` binds into the shared reducer registry and has no unregister.
//!
//! Because: `Store::Flow::Reducer` lists `Rest/Scan` and `Rest/Model` in its
//! table, but the shared crate cannot depend on Rest.

/// `Rest/Scan`: refresh the fact tables from the pinned source.
pub mod Scan;

/// `Rest/Model`: re-emit Rest's projections from the store.
pub mod Model;

/// Bind both ids to this Element's handlers.
pub mod Register;
