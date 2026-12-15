//! # Facts::Proxies: the extension-host RPC proxies VSCode declares
//!
//! ## What this is
//!
//! Every `createProxyIdentifier<Shape>('Name')` declaration in the pinned
//! upstream source: the proxy name, the shape interface it names, the module,
//! line, file digest and side.
//!
//! ## Why it exists
//!
//! The extension-host RPC surface (ext host <-> main thread) is what the IPC
//! component mirrors. Deriving the proxy identifiers from source replaces
//! hand-written lists and lets a coverage check compare `Vine.proto` against
//! the source.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.
//! - A proxy without a string-literal name: not a declared proxy id.

use oxc_ast::ast::{Argument, CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the proxy identifiers from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Proxy::Type> {
	let mut Collector = Collector { Text, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects `createProxyIdentifier<Shape>('Name')` calls from anywhere in a
/// module.
struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Proxy::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::Identifier(Callee) = &It.callee {
			if Callee.name == "createProxyIdentifier" {
				if let Some(Argument::StringLiteral(First)) =
					It.arguments.first()
				{
					if let Some(Id) = First.value.as_str() {
						let Interface = It
							.type_arguments
							.as_ref()
							.map(|Params| {
								let Span = Params.span();

								let Start =
									(Span.start as usize).min(self.Text.len());

								let End =
									(Span.end as usize).min(self.Text.len());

								self.Text[Start..End]
									.trim_start_matches('<')
									.trim_end_matches('>')
									.trim()
									.to_string()
							})
							.unwrap_or_default();

						let Start =
							(It.span.start as usize).min(self.Text.len());

						let Line = self.Text[..Start]
							.bytes()
							.filter(|Each| *Each == b'\n')
							.count() as u32
							+ 1;

						self.Out.push(Store::Proxy::Type {
							Id:Id.to_string(),

							Interface,

							Module:String::new(),

							Line:Some(Line),

							SourceSha256:None,

							Side:String::new(),

							Derivation:String::from(
								"oxc:createProxyIdentifier",
							),
						});
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
