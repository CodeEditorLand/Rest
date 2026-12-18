//! # Facts::IpcRendererUse: `ipcRenderer.invoke/send/on` callers
//!
//! ## What this is
//!
//! Every `ipcRenderer.invoke/send/sendSync/on(channel, ...)` call in the
//! pinned upstream source, as `Store::Surface` rows: plane `RendererMain`,
//! mechanism `ipcRenderer`, key the channel argument (literal, const or
//! expression text), method the call name, source `module:line`.
//!
//! ## Why it exists
//!
//! The renderer's Electron IPC calls are the caller side of the channel
//! inventory; `registerChannel` only records the handler side. As surface
//! rows, `Every_GetChannel_Has_A_Provider` can join callers to providers and
//! the unhandled channels become named holes.
//!
//! ## What it refuses
//!
//! - A call whose receiver is not the identifier `ipcRenderer`: no row.
//! - A call whose first argument is not a constant key: no row (the generic
//!   matcher records it as a mined motif instead).

use oxc_ast::ast::{CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};

/// Collect the `ipcRenderer` callers from one parsed program.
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

struct Collector<'a> {
	Text:&'a str,

	Relative:&'a str,

	Enums:&'a std::collections::HashMap<String, String>,

	Out:Vec<Store::Surface::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			let Object = match &Member.object {
				Expression::Identifier(One) => Some(One.name.as_str()),

				_ => None,
			};

			if Object == Some("ipcRenderer") {
				let Method = Member.property.name.as_str();

				if matches!(Method, "invoke" | "send" | "sendSync" | "on") {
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

							let Mechanism = String::from("ipcRenderer");

							let Line =
								crate::Facts::Match::Extract::Line_Of(self.Text, Start);

							self.Out.push(Store::Surface::Type {
								Id:Store::Surface::Id_Of(
									&Plane, &Mechanism, &Key, Method,
								),

								Plane,

								Mechanism,

								Key,

								Method:String::from(Method),

								Signature:String::new(),

								Owner:String::new(),

								Provider:String::from("Unknown"),

								Source:format!("{}:{Line}", self.Relative),

								Status:String::from("Derived"),

								Derivation:String::from("oxc:ipcRenderer"),
							});
						}
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
