//! # Rewrite::Icon: the URL chains the stylesheet and file-icon modules bake in
//!
//! ## What this is
//!
//! Appends a chain of `.replace(/vscode-file://vscode-app/.../g, location.origin
//! + ...)` calls to the expression that joins the CSS rules in
//! `iconsStyleSheet.js` and `fileIconThemeData.js`, so the scheme URLs become
//! origin URLs as the CSS is produced rather than after it is written.
//!
//! ## Why it exists
//!
//! Upstream's icon stylesheets reference `vscode-file://vscode-app/...` paths;
//! the served product lives under `/Static/Application/` on its own origin.
//! The chain is inserted at an exact anchor (`Insert::Fn`), so a changed join
//! expression is `Absent` rather than a silent miss.
//!
//! ## What it refuses
//!
//! - A module this operation does not own: `Absent`.
//! - A second rewrite: the module's own stamp (`SheetMarker`/`ThemeMarker`).
//! - An ambiguous or stale anchor: `Absent` (the dispatcher refuses it).

use super::{Outcome, Placement, Witness};

/// The chain that rewrites scheme URLs, for one placement.
pub fn ChainFor(Placement:&Placement) -> String {
	crate::Rewrite::Programs::Icon_Chain_For(
		Placement.Scheme,
		Placement.Application,
		Placement.Extension,
		Placement.FileScheme,
	)
}

/// The chain the current placement produces.
pub fn Chain() -> String { ChainFor(&Witness()) }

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

	let Owned = Normalised.ends_with("iconsStyleSheet.js")
		|| Normalised.ends_with("fileIconThemeData.js");

	match Owned {
		true => {},

		false => return Outcome::Absent,
	}

	let Anchor = match Normalised.ends_with("iconsStyleSheet.js") {
		true => crate::Rewrite::Programs::Icon_Join_Shape("rules"),

		false => crate::Rewrite::Programs::Icon_Join_Shape("cssRules"),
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
