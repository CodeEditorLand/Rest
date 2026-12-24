//! # Rewrite::Pass::Search::Marker


/// The marker the rewritten module carries (`/*! LAND_SEARCH_PROVIDER */`);
/// the bare text also recognises the plain-comment marker an earlier build
/// wrote, so a live tree is repaired, not skipped.
pub(crate) const Const:&str = "LAND_SEARCH_PROVIDER";

use std::path::Path;
use std::path::PathBuf;
