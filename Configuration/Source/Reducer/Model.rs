//! # Reducer::Model: re-emit Rest's projections from the store

/// `Rest/Model`: re-emit Rest's projections from the store.
///
/// # Errors
///
/// Returns the `Model` dispatch error as a string prefixed with `Rest/Model`.
pub fn Fn(_Store:&std::path::Path) -> Result<String, String> {

	crate::CLI::Run::Inspect::Model::Fn()
		.map(|_| String::from("derive Rest/Model -> projections refreshed"))
		.map_err(|Error| format!("Rest/Model failed: {Error}"))
}
