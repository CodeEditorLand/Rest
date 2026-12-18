//! # Rest::Reducer: Rest's own reducers behind `Store::Reducer::Run`
//!
//! ## What this is
//!
//! The two reducers whose derivation lives in Rest rather than in the shared
//! Store crate: `Scan` (one OXC pass over the pinned source, writing the fact
//! tables) and `Model` (the `Model/*.md` projections from the store). Both
//! wrap the CLI verbs that already own the work and answer the reducer output
//! string.
//!
//! ## Why it exists
//!
//! `Store::Reducer` lists `Rest/Scan` and `Rest/Model` in its table, but the
//! shared crate cannot depend on Rest; `Store::Reducer::Run` therefore refused
//! them by name. `Register` binds the ids to these handlers at Rest's startup.
//!
//! ## What it refuses
//!
//! - A verb failure: returned as the reducer's error string, never reported as
//!   a successful derivation.

/// `Rest/Scan`: refresh the fact tables from the pinned source.
pub fn Scan(_Store:&std::path::Path) -> Result<String, String> {
	crate::CLI::Dispatch::Fact::Fn()
		.map(|_| String::from("derive Rest/Scan -> fact tables refreshed"))
		.map_err(|Error| format!("Rest/Scan failed: {Error}"))
}

/// `Rest/Model`: re-emit Rest's projections from the store.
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
