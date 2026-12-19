//! # Fact::Channels: the IPC channels VSCode registers, read from its source
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Channel::Type>`: collects
//!   `registerChannel(<Key>, <handler>)` rows from one parsed program.
//! - `From_With(<Text>, &Program, &BBTreeMap) -> Vec<Store::Channel::Type>`:
//!   the same with an external enum table so an enum-member channel id resolves
//!   to its string value.
//! - `MUST` resolve a bare identifier handler to its `const`/`let` initializer
//!   in the same file (whitespace-normalised, capped at 160 chars) and take the
//!   service from the hit or the first service-shaped identifier in the handler
//!   text (mechanism: `Initializer`/`Match::Target::First_Service`).
//! - Refuses a hit whose `ID` is not `Channels` and a `registerChannel` call
//!   whose first argument is not a constant key (mechanism: filter/`Option`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty and the provider is not
//!   recorded here; only `Id`, `Line`, `Target` and `Service` are filled.
//! - Parse failures and test-fixture filtering belong to the caller
//!   (`Fact::Scan`), not this module.
//!
//! Because: the pattern is the `Channels` row in `Fact::Kinds::Defaults()`; the
//! generic `Fact::Match` matcher does the walk and this module maps its hits to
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

		let At = R!(Let_Some(Text.find(&Needle), At, {
			continue;
		}));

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

		let Resolved =
			Rest[..End].split_whitespace().collect::<Vec<_>>().join(" ");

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
	From_With(Text, Program, &bbtree::unsync::BBTreeMap::new())
}

/// Collect the registered channels from one parsed program with an external
/// enum table (`Enum.Member -> value`) so a cross-file enum member channel id
/// resolves to its string value.
pub fn From_With<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Channel::Type> {
	let Kinds = crate::Fact::Kinds::Defaults();

	crate::Fact::Match::From_With(Text, Program, &Kinds, Enums)
		.into_iter()
		.filter(|Hit| Hit.ID == "Channels")
		.map(|Hit| {
			let Target = R!(Take_Some_Or(
				Initializer(Text, &Hit.Target),
				Resolved,
				Hit.Target
			));

			let Service = match Hit.Service.is_empty() {
				true => crate::Fact::Match::Target::First_Service(&Target),

				false => Hit.Service,
			};

			Store::Channel::Type {
				Derivation:String::from("oxc:registerChannel"),

				Id:Hit.Key,

				Line:Some(Hit.Line),

				Module:String::new(),

				Service,

				Side:String::new(),

				SourceSha256:None,

				Target,
			}
		})
		.collect()
}
