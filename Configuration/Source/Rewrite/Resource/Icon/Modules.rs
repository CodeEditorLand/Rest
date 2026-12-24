//! # Rewrite::Resource::Icon::Modules

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;


/// The tree-relative modules this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Const:&[&str] = &[
	"vs/platform/theme/browser/iconsStyleSheet.js",
	"vs/workbench/services/themes/browser/fileIconThemeData.js",
];
