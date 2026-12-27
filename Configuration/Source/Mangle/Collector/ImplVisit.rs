//! # Mangle::Collector::ImplVisit: collect `#private` names in declaration order

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_private_identifier(&mut self, It:&PrivateIdentifier<'a>) {
		let Name = It.name.as_str().to_string();

		if !self.Names.contains(&Name) {
			self.Names.push(Name);
		}

		walk::walk_private_identifier(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::PrivateIdentifier;
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::Struct as Collector;
