//! # Rewrite::Icon: the URL chains the stylesheet and file-icon modules bake in
//!
//! ## Contract
//!
//! - `ChainFor(Placement: &Placement) -> String`: the replacement chain for one
//!   placement.
//! - `Chain() -> String`: the chain for `Witness()`.
//! - `Fn(Text: &str, FilePath: &str) -> Outcome`: for `iconsStyleSheet.js` or
//!   `fileIconThemeData.js`, appends the chain to the `rules` or `cssRules`
//!   join expression via `Insert::Fn`.
//! - `MUST` own only the two icon modules; another path returns `Absent`
//!   (mechanism: `ends_with` check + `match`).
//! - Refuses a second rewrite with `AlreadyPresent` when the module's marker is
//!   present (mechanism: `Insert::Fn` stamp check).
//! - Refuses an absent, ambiguous or stale anchor as `Absent` (mechanism:
//!   `match` mapping `Insert::Outcome`).
//!
//! ## Limits
//!
//! - Does not parse the module; the anchor is exact emitted text from
//!   `Program::Icon_Join_Shape`.
//! - `Absent` does not distinguish an unowned module, a missing anchor, an
//!   ambiguous anchor or a stale marker.
//!
//! Because: upstream's icon stylesheets reference scheme URLs; the served
//! product lives under the application path on its own origin.

use super::{Outcome, Placement, Witness};

/// The chain that rewrites scheme URLs, for one placement.
pub fn ChainFor(Placement:&Placement) -> String {
	crate::Rewrite::Program::Icon_Chain_For(
		Placement.Scheme,
		Placement.Application,
		Placement.Extension,
		Placement.FileScheme,
	)
}

/// The chain the current placement produces.
pub fn Chain() -> String { ChainFor(&Witness()) }

/// The tree-relative modules this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Modules:&[&str] = &[
	"vs/platform/theme/browser/iconsStyleSheet.js",

	"vs/workbench/services/themes/browser/fileIconThemeData.js",
];

/// The marker the stylesheet module carries.
pub const SheetMarker:&str = Store::Vocabulary::Marker::Icon_Stylesheet;

/// The marker the file-icon-theme module carries.
pub const ThemeMarker:&str = Store::Vocabulary::Marker::Icon_Theme;

/// Rewrite the URLs a stylesheet emitter bakes into its CSS.
///
/// The chain is appended to the expression that joins the rules, so the URLs
/// are rewritten as the CSS is produced rather than after it is written.
pub fn Fn(Text:&str, FilePath:&str) -> Outcome {
	let Normalised = FilePath.replace('\\', "/");

	match Normalised.ends_with("iconsStyleSheet.js")
		|| Normalised.ends_with("fileIconThemeData.js")
	{
		true => {},

		false => return Outcome::Absent,
	}

	let Anchor = match Normalised.ends_with("iconsStyleSheet.js") {
		true => crate::Rewrite::Program::Icon_Join_Shape("rules"),

		false => crate::Rewrite::Program::Icon_Join_Shape("cssRules"),
	};

	let Stamp = match Normalised.ends_with("iconsStyleSheet.js") {
		true => SheetMarker,

		false => ThemeMarker,
	};

	let Chain = Chain();

	match crate::Insert::Fn(Text, &Anchor, &Chain, Stamp) {
		crate::Insert::Outcome::Inserted(Each) => Outcome::Rewritten(Each),

		crate::Insert::Outcome::AlreadyPresent => Outcome::AlreadyPresent,

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::Absent(_)
		| crate::Insert::Outcome::Ambiguous(_)
		| crate::Insert::Outcome::Stale(_) => Outcome::Absent,
	}
}
