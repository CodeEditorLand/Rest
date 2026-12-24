//! # Rewrite::Resource::Icon: the URL chains the stylesheet and file-icon modules bake in
//!
//! ## Contract
//!
//! - `ChainFor(Placement: &Placement) -> String`: the replacement chain for one
//!   placement.
//! - `Chain() -> String`: the chain for `Witness::Fn()`.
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

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Rewrite::Resource::Icon::Chain::Fn as Chain;
use crate::Rewrite::Resource::Icon::SheetMarker::Const as SheetMarker;
use crate::Rewrite::Resource::Icon::ThemeMarker::Const as ThemeMarker;

pub mod ChainFor;

pub mod Chain;

pub mod Modules;

pub mod SheetMarker;

pub mod ThemeMarker;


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
		true => crate::Rewrite::Shapes::Program::Substitute::Icon_Join_Shape::Fn("rules"),

		false => crate::Rewrite::Shapes::Program::Substitute::Icon_Join_Shape::Fn("cssRules"),
	};

	let Stamp = match Normalised.ends_with("iconsStyleSheet.js") {
		true => SheetMarker,

		false => ThemeMarker,
	};

	let Chain = Chain();

	match crate::Insert::Fn::Fn(Text, &Anchor, &Chain, Stamp) {
		crate::Insert::Outcome::Enum::Inserted(Each) => Outcome::Rewritten(Each),

		crate::Insert::Outcome::Enum::AlreadyPresent => Outcome::AlreadyPresent,

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::Enum::Absent(_)
		| crate::Insert::Outcome::Enum::Ambiguous(_)
		| crate::Insert::Outcome::Enum::Stale(_) => Outcome::Absent,
	}
}
