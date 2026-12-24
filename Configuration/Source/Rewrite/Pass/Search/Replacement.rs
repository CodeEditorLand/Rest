//! # Rewrite::Pass::Search::Replacement

use std::path::Path;
use std::path::PathBuf;


/// The compiled `Search/Service.ts` replacement module: a `SearchService`
/// subclass registering the Mountain-backed file and text providers. Live
/// when the watch compiled it.
pub(crate) fn Fn() -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn(
		"Search",
		"Service",
		crate::Rewrite::Macro::Compiled::Compiled!("Search", "Service"),
	)
}
