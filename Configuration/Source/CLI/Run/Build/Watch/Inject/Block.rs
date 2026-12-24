//! # CLI::Run::Build::Watch::Inject::Block: the injected block text for a port
//!
//! ## Contract
//!
//! - `Fn(<Port>) -> String`: the marked block text naming `Port`, with the
//!   script's `__LAND_PORT__` placeholder replaced.
//!
//! ## Limits
//!
//! - The block is built as text; it is not validated as HTML.

use super::Contract::Live_Reload_Program;
use super::Contract::Marker_Begin;
use super::Contract::Marker_End;

/// The block text for `Port`.
pub(super) fn Fn(Port:u16) -> String {
	let Script = Live_Reload_Program::Const
		.trim_end()
		.replace("__LAND_PORT__", &Port.to_string());

	format!("{Marker_Begin}<script>{Script}</script>{Marker_End}", Marker_Begin = Marker_Begin::Const, Marker_End = Marker_End::Const)
}
