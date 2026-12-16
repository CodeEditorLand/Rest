//! # Facts::Channels: the IPC channels VSCode registers, read from its source
//!
//! ## What this is
//!
//! Every `registerChannel('id', handler)` call in the pinned upstream source:
//! the channel id, the handler expression (evidence), the service interface the
//! handler is built from when the text names one, the module, line, file digest
//! and side.
//!
//! ## Why it exists
//!
//! The IPC component needs the map of channels VSCode registers. Today that map
//! is hand-written in the bridge; this derivation reads it from the source
//! through OXC and writes it into redb.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped, never guessed at.
//! - A test fixture: channels registered only in tests are not part of the
//!   product.
//! - A `registerChannel` call whose first argument is not a string literal: not
//!   a declared channel id.
//!
//! The pattern is the `Channels` row in `crate::Facts::Kinds::Defaults()`; the
//! generic `Facts::Match` matcher does the walk, this module maps its hits to
//! `Store::Channel` rows.

/// Collect the registered channels from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Channel::Type> {
	let Kinds = crate::Facts::Kinds::Defaults();

	crate::Facts::Match::From(Text, Program, &Kinds)
		.into_iter()
		.filter(|Hit| Hit.Id == "Channels")
		.map(|Hit| {
			Store::Channel::Type {
				Id:Hit.Key,

				Target:Hit.Target,

				Service:Hit.Service,

				Module:String::new(),

				Line:Some(Hit.Line),

				SourceSha256:None,

				Side:String::new(),

				Derivation:String::from("oxc:registerChannel"),
			}
		})
		.collect()
}
