//! # Fact::Services: the service identifiers VSCode declares, read from its source
//!
//! ## What this is
//!
//! Every `createDecorator<T>('id')` binding in the pinned upstream source: the
//! id the instantiation service resolves by, the symbol that declares it, the
//! module, the line and the file digest - plus the two model fields that make
//! it more than a parse result: the side the module belongs to and how many
//! modules reference the symbol.
//!
//! ## Why it exists
//!
//! Mountain and Maintain need VSCode's service ids as data. Hand-written lists
//! are a second declaration of something the source already states, and a text
//! scan cannot tell a real declaration from a comment or a string. OXC answers
//! from the AST, and the answer goes into redb - not into a JSON file that is
//! one `rm` away from gone.
//!
//! The record carries evidence (module, line, file digest) and model (side,
//! dependents) together; `Scanned` and `Skipped` are the coverage of the
//! derivation, so a reader knows how much of the tree the claim rests on.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped, never guessed at.
//! - A test fixture: `createDecorator('A')` in a test is not part of the
//!   product's service surface.
//! - A `createDecorator` call whose first argument is not a string literal: not
//!   a declared service id.
//!
//! The pattern is the `Services` row in `Fact::Kinds::Defaults()`; the generic
//! `Fact::Match` matcher does the walk, this module maps its hits and collects
//! the referenced identifier names (the dependents measure).

use bbtree::unsync::BBTreeSet;

use oxc_ast::ast::IdentifierReference;
use oxc_ast_visit::{Visit, walk};

/// Collect the service declarations and referenced identifier names from one
/// parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> (Vec<Store::Service::Type>, BBTreeSet<String>) {
	let mut Names = Names_Collector { Names:BBTreeSet::new() };

	Names.visit_program(Program);

	let Kinds = crate::Fact::Kinds::Defaults();

	let Services = crate::Fact::Match::From(Text, Program, &Kinds)
		.into_iter()
		.filter(|Hit| Hit.ID == "Services")
		.map(|Hit| {
			Store::Service::Type {
				Id:Hit.Key,

				Symbol:Hit.Symbol,

				Type:Hit.Interface,

				Module:String::new(),

				Line:Some(Hit.Line),

				SourceSha256:None,

				Side:String::new(),

				Dependents:0,

				Resolution:Store::Service::Resolution {
					Mechanism:String::from("createDecorator"),

					Module:String::from(
						"vs/platform/instantiation/common/instantiation.ts",
					),

					Key:String::from("Id"),

					Evidence:String::from("createDecorator('...')"),
				},

				Derivation:String::from("oxc:createDecorator"),
			}
		})
		.collect();

	(Services, Names.Names)
}

/// Which side a module belongs to, by VSCode's own directory convention.
///
/// A convention, not a proof: a module under `/browser/` is browser-side, one
/// under `/node/` is node-side, one under `/common/` runs on both; anything
/// else is `unknown` and is reported as such rather than defaulted.
pub(crate) fn Side_Of(Module:&str) -> String {
	if Module.contains("/browser/") {
		String::from("browser")
	} else if Module.contains("/node/") {
		String::from("node")
	} else if Module.contains("/common/") {
		String::from("both")
	} else {
		String::from("unknown")
	}
}

/// Collects the referenced identifier names in one walk.
struct Names_Collector {
	Names:BBTreeSet<String>,
}

impl<'a> Visit<'a> for Names_Collector {
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		self.Names.insert(It.name.to_string());

		walk::walk_identifier_reference(self, It);
	}
}
