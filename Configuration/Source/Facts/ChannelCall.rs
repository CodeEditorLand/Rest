//! # Facts::ChannelCall: `channel.call(method, arg)` sites as surfaces
//!
//! ## What this is
//!
//! Every `X.call("method", ...)` where the receiver is a channel-shaped
//! identifier (`channel`, `Channel`, `…Channel`, `…channel`), as
//! `Store::Surface` rows: plane `RendererMain`, mechanism `channel-call`, key
//! the method argument (literal, const or expression text), source
//! `module:line`, signature the receiver text.
//!
//! ## Why it exists
//!
//! `IChannel.call(command, arg)` is the method-level surface: the channel id
//! is the caller's own state, the method is the first argument. As rows,
//! every method call is an inventory entry that joins to the channel's
//! registered handler and its provider state.
//!
//! ## What it refuses
//!
//! - A call whose receiver is not channel-shaped, or whose property is not
//!   `call`: no row.
//! - A call whose first argument is not a constant key: no row.

use oxc_ast::ast::{CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};

/// Collect the channel-call sites from one parsed program.
pub fn From(
	Text:&str,

	Program:&oxc_ast::ast::Program<'_>,

	Relative:&str,

	Enums:&std::collections::HashMap<String, String>,
) -> Vec<Store::Surface::Type> {
	let mut Collector = Collector { Text, Relative, Enums, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

fn Channel_Shaped(Name:&str) -> bool {
	Name == "channel"
		|| Name == "Channel"
		|| Name.ends_with("Channel")
		|| Name.ends_with("channel")
}

struct Collector<'a> {
	Text:&'a str,

	Relative:&'a str,

	Enums:&'a std::collections::HashMap<String, String>,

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
							crate::Facts::Match::Extract::Key_Of(
								self.Text,
								It,
								"0",
								"Const",
								self.Enums,
							)
						{
							if !Key.is_empty() {
								let Plane = String::from("RendererMain");

								let Mechanism = String::from("channel-call");

								let Line = crate::Facts::Match::Extract::Line_Of(
									self.Text, Start,
								);

								self.Out.push(Store::Surface::Type {
									Id:Store::Surface::Id_Of(
										&Plane, &Mechanism, &Key, "",
									),

									Plane,

									Mechanism,

									Key,

									Method:String::new(),

									Signature:String::from(Receiver),

									Owner:String::new(),

									Provider:String::from("Unknown"),

									Source:format!("{}:{Line}", self.Relative),

									Status:String::from("Derived"),

									Derivation:String::from("oxc:channel-call"),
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
