//! # Rewrite::Pass::Search::Original: the compiled `Search/Registration.ts` anchor: the upstream registration text the rewrite replaces

/// The compiled `Search/Registration.ts` anchor: the upstream registration
/// text the rewrite replaces. Live when the watch compiled it.
pub(crate) fn Fn() -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn(
		"Search",
		"Registration",
		crate::Rewrite::Macro::Compiled::Compiled!("Search", "Registration"),
	)
}

use std::path::{Path, PathBuf};
