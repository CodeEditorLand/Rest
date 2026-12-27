//! # Fact::Surface::VSCodeAPI::Collector::ImplVisit: record `vscode` API reads
//!
//! ## Contract
//!
//! - `Visit::visit_static_member_expression`: records a
//!   `vscode.<namespace>.<member>` read as a surface row.
//!
//! ## Limits
//!
//! - Only static member expressions of depth two below the `vscode` identifier
//!   are recorded.

impl<'a> Visit<'a> for Collector<'a> {
	/// Record a `vscode.<namespace>.<member>` read as a surface row.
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

					let Line = self.Lines.Line(It.span().start);

					self.Out.push(Store::Inventory::Surface::Type {
						Derivation:String::from("oxc:vscode-api"),

						ID:Store::Inventory::Surface::ID_Of::Fn(
							&Plane, &Mechanism, &Key, "",
						),

						Key,

						Mechanism,

						Method:String::new(),

						Owner:String::new(),

						Plane,

						Provider:String::from("Unknown"),

						Signature:String::new(),

						Source:format!("{}:{Line}", self.Relative),

						Status:String::from("Derived"),
					});
				}
			}
		}

		walk::walk_static_member_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, StaticMemberExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;

use super::Struct as Collector;
