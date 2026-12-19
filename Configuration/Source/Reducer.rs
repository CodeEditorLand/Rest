//! # Rest::Reducer: Rest's own reducers behind `Store::Reducer::Run`
//!
//! ## Contract
//!
//! - `Scan(_Store: &Path) -> Result<String, String>`: runs the `Fact` dispatch
//!   and returns the `Rest/Scan` reducer output or an error string.
//! - `Model(_Store: &Path) -> Result<String, String>`: runs the `Model`
//!   dispatch and returns the `Rest/Model` reducer output or an error string.
//! - `Register()`: binds `Rest/Scan` and `Rest/Model` to `Scan` and `Model` in
//!   `Store::Reducer`.
//! - Refuses a verb failure as a successful derivation: returns
//!   `Err(format!("<id> failed: <error>"))` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Ignores the passed store path; both handlers delegate to the CLI
//!   dispatch.
//! - `Register` binds into the shared reducer registry and has no unregister.
//!
//! Because: `Store::Reducer` lists `Rest/Scan` and `Rest/Model` in its table,
//! but the shared crate cannot depend on Rest.

/// `Rest/Scan`: refresh the fact tables from the pinned source.
///
/// # Errors
///
/// Returns the `Fact` dispatch error as a string prefixed with `Rest/Scan`.
pub fn Scan(_Store:&std::path::Path) -> Result<String, String> {
	crate::CLI::Dispatch::Fact::Fn()
		.map(|_| String::from("derive Rest/Scan -> fact tables refreshed"))
		.map_err(|Error| format!("Rest/Scan failed: {Error}"))
}

/// `Rest/Model`: re-emit Rest's projections from the store.
///
/// # Errors
///
/// Returns the `Model` dispatch error as a string prefixed with `Rest/Model`.
pub fn Model(_Store:&std::path::Path) -> Result<String, String> {
	crate::CLI::Dispatch::Model::Fn()
		.map(|_| String::from("derive Rest/Model -> projections refreshed"))
		.map_err(|Error| format!("Rest/Model failed: {Error}"))
}

/// Bind both ids to this Element's handlers.
pub fn Register() {
	Store::Reducer::Register("Rest/Scan", Scan);

	Store::Reducer::Register("Rest/Model", Model);
}
