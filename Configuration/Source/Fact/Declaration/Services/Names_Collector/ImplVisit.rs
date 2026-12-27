//! # Fact::Declaration::Services::Names_Collector::ImplVisit: record identifier names
//!
//! ## Contract
//!
//! - `Visit::visit_identifier_reference`: records every identifier reference
//!   name in the program.
//!
//! ## Limits
//!
//! - It records names only, not bindings.

impl<'a> Visit<'a> for Collector {
	/// Record every identifier reference name in the program.
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		self.Names.insert(It.name.to_string());

		walk::walk_identifier_reference(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::IdentifierReference;
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::Struct as Collector;
