//! # Facts::VscodeApi: `vscode.<namespace>.<member>` reads as surfaces
//!
//! ## What this is
//!
//! Every `vscode.<namespace>.<member>` member read in the pinned source (the
//! extension API plane), as `Store::Surface` rows: plane `RendererExtHost`,
//! mechanism `vscode-api`, key `<namespace>.<member>`, source `module:line`.
//!
//! ## Why it exists
//!
//! The extension API is the declared universe of what extensions can call.
//! As rows, the API surface is one inventory that joins to the schema and to
//! the provider state; a namespace the host does not provide becomes a named
//! hole instead of an undefined at runtime.
//!
//! ## What it refuses
//!
//! - A member read whose receiver is not `vscode.<namespace>`: no row.

use oxc_ast::ast::{Expression, StaticMemberExpression};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the `vscode.<namespace>.<member>` reads from one parsed program.
pub fn From(
	Text:&str,

	Program:&oxc_ast::ast::Program<'_>,

	Relative:&str,
) -> Vec<Store::Surface::Type> {
	let mut Collector = Collector { Text, Relative, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,

	Relative:&'a str,

	Out:Vec<Store::Surface::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		if let Expression::StaticMemberExpression(Namespace) = &It.object {
			if let Expression::Identifier(Root) = &Namespace.object {
				if Root.name.as_str() == "vscode" {
					let Key = format!(
						"{}.{}",
						Namespace.property.name.as_str(),
						It.property.name.as_str()
					);

					let Plane = String::from("RendererExtHost");

					let Mechanism = String::from("vscode-api");

					let Line = crate::Facts::Match::Extract::Line_Of(
						self.Text,
						It.span().start,
					);

					self.Out.push(Store::Surface::Type {
						Id:Store::Surface::Id_Of(&Plane, &Mechanism, &Key, ""),

						Plane,

						Mechanism,

						Key,

						Method:String::new(),

						Signature:String::new(),

						Owner:String::new(),

						Provider:String::from("Unknown"),

						Source:format!("{}:{Line}", self.Relative),

						Status:String::from("Derived"),

						Derivation:String::from("oxc:vscode-api"),
					});
				}
			}
		}

		walk::walk_static_member_expression(self, It);
	}
}
