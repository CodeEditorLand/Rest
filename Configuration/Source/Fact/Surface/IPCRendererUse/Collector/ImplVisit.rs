//! # Fact::Surface::IPCRendererUse::Collector::ImplVisit: record `ipcRenderer` calls
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records `ipcRenderer.invoke/send/sendSync/
//!   on(<Key>, ...)` calls as surface rows.
//!
//! ## Limits
//!
//! - Only a direct `ipcRenderer` identifier receiver and a constant key are
//!   recognised.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if (match &Member.object {
				Expression::Identifier(One) => Some(One.name.as_str()),

				_ => None,
			}) == Some("ipcRenderer")
			{
				let Method = Member.property.name.as_str();

				if matches!(Method, "invoke" | "send" | "sendSync" | "on") {
					if let Some((Key, Start)) =
						crate::Fact::Analysis::Match::Extract::Key::Fn(
							self.Text, It, "0", "Const", self.Enums,
						) {
						if !Key.is_empty() {
							let Plane = String::from("RendererMain");

							let Mechanism = String::from("ipcRenderer");

							let Line = self.Lines.Line(Start);

							self.Out.push(Store::Inventory::Surface::Type {
								Derivation: String::from("oxc:ipcRenderer"),

								ID: Store::Inventory::Surface::ID_Of::Fn(
									&Plane, &Mechanism, &Key, Method,
								),

								Key,

								Mechanism,

								Method: String::from(Method),

								Owner: String::new(),

								Plane,

								Provider: String::from("Unknown"),

								Signature: String::new(),

								Source: format!("{}:{Line}", self.Relative),

								Status: String::from("Derived"),
							});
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

use super::IPCRendererUseCollectorRow as Collector;
