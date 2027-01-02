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

/// The block text for `Port`.
pub(super) fn Fn(Port: u16) -> String {
	let Script = Live_Reload_Program::Const
		.trim_end()
		.replace("__LAND_PORT__", &Port.to_string());

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text(Marker_Begin::Const)
		.Text(&Hosted::HTML::Elements::Tag::Fn("script", &[], &Script))
		.Text(Marker_End::Const);

	Out.Finish()
}

use super::Contract::{Live_Reload_Program, Marker_Begin, Marker_End};
