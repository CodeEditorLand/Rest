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

pub mod ChainFor;

pub mod Chain;

pub mod Rebase;

pub mod SheetMarker;

pub mod StorageMarker;

pub mod ThemeMarker;

/// Rewrite the URLs a stylesheet emitter bakes into its CSS.
///
/// The chain is appended to the expression that joins the rules, so the URLs
/// are rewritten as the CSS is produced rather than after it is written.
pub fn Fn(Text: &str, FilePath: &str) -> Outcome {
	let Normalised = Spatial::Path::Slash::Fn(FilePath);

	match Normalised.ends_with("iconsStyleSheet.js")
		|| Normalised.ends_with("fileIconThemeData.js")
	{
		true => {},

		false => return Outcome::Absent,
	}

	let Anchor = match Normalised.ends_with("iconsStyleSheet.js") {
		true => {
			crate::Rewrite::Shapes::Program::Substitute::Icon_Join_Shape::Fn(
				"rules",
			)
		},

		false => {
			crate::Rewrite::Shapes::Program::Substitute::Icon_Join_Shape::Fn(
				"cssRules",
			)
		},
	};

	let Stamp = match Normalised.ends_with("iconsStyleSheet.js") {
		true => SheetMarker,

		false => ThemeMarker,
	};

	let Chain = Chain();

	let mut Current = Text.to_string();

	let mut Applied = false;

	match crate::Insert::Fn::Fn(Text, &Anchor, &Chain, Stamp) {
		crate::Insert::Outcome::InsertOutcomeEnum::Inserted(Each) => {
			Current = Each;

			Applied = true;
		},

		crate::Insert::Outcome::InsertOutcomeEnum::AlreadyPresent => {},

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::InsertOutcomeEnum::Absent(_)
		| crate::Insert::Outcome::InsertOutcomeEnum::Ambiguous(_)
		| crate::Insert::Outcome::InsertOutcomeEnum::Stale(_) => {
			return Outcome::Absent;
		},
	}

	// The generated CSS stores absolute loopback URLs. Upstream persists it
	// (`toStorage`) and applies it at startup on the next run
	// (`fromStorageData`) before regenerating, while the served page origin
	// uses a new ephemeral port. Rebase the restored stylesheet onto the
	// current origin so the first icon-font request never targets the prior
	// run's port.
	if Normalised.ends_with("fileIconThemeData.js") {
		match crate::Insert::Fn::Fn(
			&Current,
			"const data = JSON.parse(input);",
			&Rebase(),
			StorageMarker,
		) {
			crate::Insert::Outcome::InsertOutcomeEnum::Inserted(Each) => {
				Current = Each;

				Applied = true;
			},

			crate::Insert::Outcome::InsertOutcomeEnum::AlreadyPresent => {},

			crate::Insert::Outcome::InsertOutcomeEnum::Absent(_)
			| crate::Insert::Outcome::InsertOutcomeEnum::Ambiguous(_)
			| crate::Insert::Outcome::InsertOutcomeEnum::Stale(_) => {
				return Outcome::Absent;
			},
		}
	}

	match Applied {
		true => Outcome::Rewritten(Current),

		false => Outcome::AlreadyPresent,
	}
}

use crate::Rewrite::{
	Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Placement::ContractPlacementRow as Placement,
		Witness::Fn as Witness,
	},
	Resource::Icon::{
		Chain::Fn as Chain,
		Rebase::Fn as Rebase,
		SheetMarker::Const as SheetMarker,
		StorageMarker::Const as StorageMarker,
		ThemeMarker::Const as ThemeMarker,
	},
};
