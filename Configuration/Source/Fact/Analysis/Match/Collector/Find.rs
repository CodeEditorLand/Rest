//! # Fact::Analysis::Match::Collector::Find: the first claimed kind matching a node
//!
//! ## Contract
//!
//! - `Find(&self, <Node>, <Callee>, <Form>) ->
//!   Option<&Store::Knowledge::FactKind::Type>`: the first claimed kind
//!   matching the node kind, callee name and form.
//!
//! ## Limits
//!
//! - A row whose `Claimed` is false never matches.

impl<'a> MatchCollectorRow<'a> {
	/// The first claimed kind matching the node kind, callee name and form.
	pub(crate) fn Find(
		&self,

		Node: &str,

		Callee: &str,

		Form: &Expression<'_>,
	) -> Option<&Store::Knowledge::FactKind::Type> {
		self.Kinds.iter().find(|Each| {
			Each.Claimed
				&& Each.Node == Node
				&& Each.Callee.split(',').any(|Name| Name.trim() == Callee)
				&& super::super::Form::Fn(&Each.Form, Form)
		})
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;

use super::MatchCollectorRow;
