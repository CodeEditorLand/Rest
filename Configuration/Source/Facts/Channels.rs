//! # Facts::Channels: the IPC channels VSCode registers, read from its source
//!
//! ## What this is
//!
//! Every `registerChannel('id', handler)` call in the pinned upstream source:
//! the channel id, the handler expression (evidence) - a bare identifier
//! handler resolved to its `const`/`let` initializer in the same file - the
//! service interface the handler is built from when the text names one, the
//! module, line, file digest and side.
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

/// Resolve a bare identifier handler (`encryptionChannel`) to its `const` or
/// `let` initializer in the same file, whitespace-normalised and capped at
/// 160 chars.
fn Initializer(Text:&str, Name:&str) -> Option<String> {
	if Name.is_empty() {
		return None;
	}

	let Bare = Name
		.chars()
		.all(|Each| Each.is_ascii_alphanumeric() || Each == '_' || Each == '$');

	if !Bare {
		return None;
	}

	for Keyword in ["const ", "let "] {
		let Needle = format!("{Keyword}{Name} =");

		let Some(At) = Text.find(&Needle) else {
			continue;
		};

		let Rest = &Text[At + Needle.len()..];

		let mut Depth:i32 = 0;

		let mut End = Rest.len();

		for (Index, Char) in Rest.char_indices() {
			match Char {
				'(' | '{' | '[' => Depth += 1,

				')' | '}' | ']' => {
					Depth -= 1;

					if Depth < 0 {
						End = Index;

						break;
					}
				},

				';' if Depth == 0 => {
					End = Index;

					break;
				},

				_ => {},
			}
		}

		let Resolved = Rest[..End]
			.split_whitespace()
			.collect::<Vec<_>>()
			.join(" ");

		if !Resolved.is_empty() {
			return Some(Resolved.chars().take(160).collect());
		}
	}

	None
}

/// Collect the registered channels from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Channel::Type> {
	From_With(Text, Program, &std::collections::HashMap::new())
}

/// Collect the registered channels from one parsed program with an external
/// enum table (`Enum.Member -> value`) so a cross-file enum member channel id
/// resolves to its string value.
pub fn From_With<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Enums:&std::collections::HashMap<String, String>,
) -> Vec<Store::Channel::Type> {
	let Kinds = crate::Facts::Kinds::Defaults();

	crate::Facts::Match::From_With(Text, Program, &Kinds, Enums)
		.into_iter()
		.filter(|Hit| Hit.ID == "Channels")
		.map(|Hit| {
			let Target = match Initializer(Text, &Hit.Target) {
				Some(Resolved) => Resolved,

				None => Hit.Target,
			};

			let Service = match Hit.Service.is_empty() {
				true => crate::Facts::Match::Target::First_Service(&Target),

				false => Hit.Service,
			};

			Store::Channel::Type {
				Id:Hit.Key,

				Target,

				Service,

				Module:String::new(),

				Line:Some(Hit.Line),

				SourceSha256:None,

				Side:String::new(),

				Derivation:String::from("oxc:registerChannel"),
			}
		})
		.collect()
}
