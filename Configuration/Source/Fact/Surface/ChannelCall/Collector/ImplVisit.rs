//! # Fact::Surface::ChannelCall::Collector::ImplVisit: record channel-call sites
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records `X.call(<Key>, ...)` where `X` is
//!   channel-shaped, as surface rows.
//!
//! ## Limits
//!
//! - Only a direct identifier receiver and a constant key are recognised.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if Member.property.name.as_str() == "call" {
				if let Some(Receiver) = match &Member.object {
					Expression::Identifier(One) => Some(One.name.as_str()),

					_ => None,
				} {
					if Channel_Shaped::Fn(Receiver) {
						if let Some((Key, Start)) =
							crate::Fact::Analysis::Match::Extract::Key::Fn(
								self.Text, It, "0", "Const", self.Enums,
							) {
							if !Key.is_empty() {
								let Plane = String::from("RendererMain");

								let Mechanism = String::from("channel-call");

								let Line = self.Lines.Line(Start);

								self.Out.push(
									Store::Inventory::Surface::Type {
										Derivation: String::from(
											"oxc:channel-call",
										),

										ID:
											Store::Inventory::Surface::ID_Of::Fn(
												&Plane, &Mechanism, &Key, "",
											),

										Key,

										Mechanism,

										Method: String::new(),

										Owner: String::new(),

										Plane,

										Provider: String::from("Unknown"),

										Signature: String::from(Receiver),

										Source: format!(
											"{}:{Line}",
											self.Relative
										),

										Status: String::from("Derived"),
									},
								);
							}
						}
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{CallExpression, Expression},
	Traverse::{Visit, walk},
};

use super::{super::Channel_Shaped, ChannelCallCollectorRow as Collector};
