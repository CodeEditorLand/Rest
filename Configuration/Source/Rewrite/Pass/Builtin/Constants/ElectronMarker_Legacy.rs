//! # Rewrite::Pass::Builtin::Constants::ElectronMarker_Legacy

use std::path::Path;
use std::path::PathBuf;


/// The plain-comment electron marker an earlier build wrote; still located so
/// a live tree carrying the old wrapper is repaired, not doubled.
pub(crate) const Const:&str =
	"/* LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */";
