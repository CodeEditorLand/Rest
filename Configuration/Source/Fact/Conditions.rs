//! # Fact::Conditions: the host conditions the source asks about
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Condition::Type>`: records every
//!   `isWindows`, `isMacintosh`, `isLinux`, `isWeb`, `isNative` identifier
//!   reference and `process.platform` member read, with `Kind`, `Expression`
//!   and `Line`.
//! - `MUST` record the condition kind as both `Kind` and `Expression`
//!   (mechanism: `Push`).
//! - Refuses a condition on a computed or dynamic platform lookup: it is not
//!   recorded as a known kind (mechanism: `match`/`StaticMemberExpression`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty; only `Kind`,
//!   `Expression`, `Line` and `Derivation` are filled.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: a variant build may only keep what its host can reach, so the
//! condition sites are the evidence for what is reachable and what is pruned.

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

	let mut Collector = Collector { Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects condition sites from anywhere in a module.
struct Collector<'a> {

	Text:&'a str,

	Out:Vec<Store::Condition::Type>,
}

impl<'a> Collector<'a> {

	/// Record one condition row at the 1-based line of `Start`.
	fn Push(&mut self, Kind:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()

			as u32
			+ 1;

		self.Out.push(Store::Condition::Type {
			Derivation:String::from("oxc:condition"),

			Expression:Kind.to_string(),

			Kind:Kind.to_string(),

			Line:Some(Line),

			Module:String::new(),

			Side:String::new(),

			SourceSha256:None,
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
