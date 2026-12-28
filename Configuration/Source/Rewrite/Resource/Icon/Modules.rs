//! # Rewrite::Resource::Icon::Modules

/// The tree-relative modules this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Const:&[&str] = &[
	"vs/platform/theme/browser/iconsStyleSheet.js",

	"vs/workbench/services/themes/browser/fileIconThemeData.js",
];

use crate::Rewrite::Contract::{
	Outcome::Enum as Outcome,
	Placement::Struct as Placement,
	Witness::Fn as Witness,
};
