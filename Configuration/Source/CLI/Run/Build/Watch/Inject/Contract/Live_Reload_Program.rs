//! # CLI::Run::Build::Watch::Inject::Contract::Live_Reload_Program: the compiled client
//!
//! ## Contract
//!
//! - `Const: &str`: the compiled `Inject/LiveReload.ts` program, the
//!   live-reload EventSource client.
//!
//! ## Limits
//!
//! - It is embedded at build time from `OUT_DIR`.

/// The compiled `Inject/LiveReload.ts` program: the live-reload EventSource
/// client.
pub(crate) const Const: &str = crate::Rewrite::Macro::Script::Script!(
	"CLI/Run/Build/Watch/Inject/LiveReload"
);
