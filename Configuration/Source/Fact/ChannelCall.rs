//! # Fact::ChannelCall: `channel.call(method, arg)` sites as surfaces
//!
//! ## Contract
//!
//! - `From(<Text>, &Program, <Relative>, &BBTreeMap) ->
//!   Vec<Store::Surface::Type>`: every `X.call(<Key>, ...)` where `X` is a
//!   channel-shaped identifier (`channel`, `Channel`, or ending in
//!   `Channel`/`channel`), as surface rows: plane `RendererMain`, mechanism
//!   `channel-call`, key `<Key>`, source `<Relative>:<Line>`, signature the
//!   receiver text…
//! - `MUST` resolve `<Key>` through the literal, file-local constant or enum
//!   table forms (`Match::Extract::Key::Fn` with value form `Const`)...
//! - Refuses a call whose receiver is not channel-shaped or whose property is
//!   not `call`, and a call whose first argument is not a constant key
//!   (mechanism: `match`/`Option`).
//!
//! ## Limits
//!
//! - Only a direct identifier receiver is recognised; a member or parenthesised
//!   receiver produces no row.
//! - The row's method and owner are left empty, and the provider is `Unknown`.
//!
//! Because: `IChannel.call(command, arg)` is the method-level surface, so every
//! method call becomes an inventory entry that joins to its handler and
//! provider.

use oxc_ast::ast::{CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};

/// Collect the channel-call sites from one parsed program.
pub fn From(
	Text:&str,

	Program:&oxc_ast::ast::Program<'_>,

	Relative:&str,

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Surface::Type> {
	let mut Collector = Collector {
		Enums,

		Lines:crate::Fact::Match::Extract::Index::Struct::New(Text),

		Out:Vec::new(),

		Relative,

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// Whether an identifier name is channel-shaped.
fn Channel_Shaped(Name:&str) -> bool {
	Name == "channel"
		|| Name == "Channel"
		|| Name.ends_with("Channel")
		|| Name.ends_with("channel")
}

/// Collects channel-call surfaces from one program.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The line index of `Text`.
	Lines:crate::Fact::Match::Extract::Index::Struct,

	/// The repo-relative module path recorded in each row's source.
	Relative:&'a str,

	/// The enum table used to resolve enum-member keys.
	Enums:&'a bbtree::unsync::BBTreeMap<String, String>,

	/// The surfaces collected so far.
	Out:Vec<Store::Surface::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if Member.property.name.as_str() == "call" {
				let Receiver = match &Member.object {
					Expression::Identifier(One) => Some(One.name.as_str()),

					_ => None,
				};

				if let Some(Receiver) = Receiver {
					if Channel_Shaped(Receiver) {
						if let Some((Key, Start)) =
							crate::Fact::Match::Extract::Key::Fn(
								self.Text, It, "0", "Const", self.Enums,
							) {
							if !Key.is_empty() {
								let Plane = String::from("RendererMain");

								let Mechanism = String::from("channel-call");

								let Line = self.Lines.Line(Start);

								self.Out.push(Store::Surface::Type {
									Derivation:String::from("oxc:channel-call"),

									ID:Store::Surface::Id_Of(
										&Plane, &Mechanism, &Key, "",
									),

									Key,

									Mechanism,

									Method:String::new(),

									Owner:String::new(),

									Plane,

									Provider:String::from("Unknown"),

									Signature:String::from(Receiver),

									Source:format!("{}:{Line}", self.Relative),

									Status:String::from("Derived"),
								});
							}
						}
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
