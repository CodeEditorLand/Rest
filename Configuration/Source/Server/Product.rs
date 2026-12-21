//! # Server::Product: the product policy a live module is realised under
//!
//! ## Contract
//!
//! - `Struct`: the product policy one tree (or one live module) is
//!   transformed under - `Defines` (store fold rules for the active variant),
//!   `Drag` (selectors extracted from the tree's CSS), `Disable` and
//!   `DisableUIFixes` (the gates the caller read once).
//! - `Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct`: resolves the
//!   store's fold rules (`Define::Rules` with `Define::Variant`) and extracts
//!   the drag selectors (`Rewrite::Drag::Extract`).
//! - `Policy(&self) -> Apply::Policy<'_>`: the whole-tree policy
//!   `Apply::Configured` takes.
//! - `Realize(&self, Module:&str, Text:&str) -> Realize::Outcome`: runs
//!   `Realize::Fn` on one module with the same policy (`MapExists: false`,
//!   `Bundled: false`, no contracts - the additive product policy).
//! - `Configured(&self, Out:&Path) -> Apply::Report`: the whole-tree walk with
//!   `Policy`.
//! - `MUST` be the one owner of the policy: `Server::Fn` and the live watch
//!   both build it here, so a gate or fold rule cannot differ between a tree
//!   build and a watched module.
//!
//! ## Limits
//!
//! - Extracts drag selectors from `Out` on every call; it does not cache them.
//! - `Realize` does not consult a `.map` sibling (`MapExists: false`).

use std::path::Path;

use crate::{Apply, Define, Realize, Rewrite};

/// The product policy one tree (or one live module) is transformed under.
pub struct Struct {
	/// The store's fold rules for the active variant.
	pub Defines:Vec<Define::Rule>,

	/// The drag/no-drag selectors extracted from the tree's CSS.
	pub Drag:Rewrite::Drag::Selectors,

	/// The master `Disable` gate: true skips every payload and transform.
	pub Disable:bool,

	/// The `DisableUIFixes` gate: true skips the UI/rendering payloads.
	pub DisableUIFixes:bool,
}

/// Resolve the policy for `Out` under the caller's gates.
pub fn Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct {
	let Variant = crate::Define::Variant();

	let Defines = match crate::Define::Rules(
		Path::new(&crate::CLI::Run::Store::Path()),
		Variant.as_deref(),
	) {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused\tfreeze rules: {Cause}");

			Vec::new()
		},
	};

	let Drag = crate::Rewrite::Drag::Extract(Out);

	Struct { Defines, Drag, Disable, DisableUIFixes }
}

impl Struct {
	/// The whole-tree policy `Apply::Configured` takes.
	pub fn Policy(&self) -> Apply::Policy<'_> {
		Apply::Policy {
			Defines:&self.Defines,

			Drag:Some(&self.Drag),

			Skip:self.Disable,

			SkipUI:self.DisableUIFixes,

			..Apply::Policy::Empty()
		}
	}

	/// Realise one module through the same policy the tree build applies.
	pub fn Realize(&self, Module:&str, Text:&str) -> Realize::Outcome {
		Realize::Fn(
			Module,

			Text,

			&Realize::Context {
				Contracts:&[],

				MapExists:false,

				Bundled:false,

				Disable:&[],

				Configure:&[],

				Defines:&self.Defines,

				Sequential:&[],

				Services:&[],

				Skip:self.Disable,

				SkipUI:self.DisableUIFixes,

				Drag:Some(&self.Drag),
			},
		)
	}

	/// Apply the policy to every module under `Out`.
	pub fn Configured(&self, Out:&Path) -> Apply::Report {
		Apply::Configured(Out, &self.Policy())
	}
}
