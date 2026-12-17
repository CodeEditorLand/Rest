//! # Facts::Conditions: the host conditions the source asks about
//!
//! ## What this is
//!
//! Every `isWindows`, `isMacintosh`, `isLinux`, `isWeb`, `isNative` and
//! `process.platform` site in the pinned upstream source: kind, expression,
//! module, line, file digest and side.
//!
//! ## Why it exists
//!
//! A variant build may only keep what its host can reach; the condition sites
//! are the evidence for what is reachable and what is pruned, and a dynamic
//! condition becomes a refusal, never a guess.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.
//! - A condition on a computed/dynamic platform lookup: not recorded as a known
//!   kind.

use oxc_ast::ast::{Expression, IdentifierReference, StaticMemberExpression};
use oxc_ast_visit::{Visit, walk};

/// The condition identifiers that name a host question.
const Kinds:&[&str] =
	&["isWindows", "isMacintosh", "isLinux", "isWeb", "isNative"];

/// Collect the condition sites from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Condition::Type> {
	let mut Collector = Collector { Text, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects condition sites from anywhere in a module.
struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Condition::Type>,
}

impl<'a> Collector<'a> {
	fn Push(&mut self, Kind:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1;

		self.Out.push(Store::Condition::Type {
			Kind:Kind.to_string(),

			Expression:Kind.to_string(),

			Module:String::new(),

			Line:Some(Line),

			SourceSha256:None,

			Side:String::new(),

			Derivation:String::from("oxc:condition"),
		});
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		if Kinds.contains(&It.name.as_str()) {
			let Name = It.name.to_string();

			self.Push(&Name, It.span.start);
		}
	}

	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		match &It.object {
			Expression::Identifier(Object) => {
				if Object.name == "process" && It.property.name == "platform" {
					self.Push("process.platform", It.span.start);
				}
			},

			_ => {},
		}

		walk::walk_static_member_expression(self, It);
	}
}
