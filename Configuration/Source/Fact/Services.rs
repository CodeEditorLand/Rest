//! # Fact::Services: the service identifiers VSCode declares, read from its source
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> (Vec<Store::Service::Type>,
//!   BBTreeSet<String>)`: every `createDecorator<T>('id')` binding with id,
//!   symbol, type, line and resolution evidence, plus the referenced identifier
//!   names.
//! - `From_With(<Text>, <Program>, &[Store::FactKind::Type])`: the same with
//!   the caller's declared fact kinds, so a per-file scan does not rebuild the
//!   table.
//! - `Side_Of(<Module>) -> String`: `browser` for `/browser/`, `node` for
//!   `/node/`, `both` for `/common/`, else `unknown`.
//! - `MUST` take service rows from the generic `Fact::Match` walk filtered to
//!   `ID == "Services"` (mechanism: `Kinds::Defaults` + filter).
//! - `MUST` resolve a file-local string constant passed as the first
//!   `createDecorator` argument (`const ID = 'diagnosticsService'; const
//!   IDiagnosticsService = createDecorator<IDiagnosticsService>(ID);`) through
//!   the `Consts` table (mechanism: `Fact::Match::Extract::Key::Fn`).
//! - Refuses a `createDecorator` call whose first argument is neither a string
//!   literal nor a file-local string constant as a service id (mechanism:
//!   `Fact::Match` key extraction).
//! - Refuses a module path outside the three directory conventions as a guessed
//!   side: it returns `unknown` (mechanism: `match`/else).
//!
//! ## Limits
//!
//! - Does not filter test fixtures: a `createDecorator('A')` in a test file is
//!   collected like any other.
//! - Leaves `Module`, `Side` and `SourceSha256` empty or `None` for the scan to
//!   fill; `Dependents` starts at 0.
//! - `Side_Of` is a directory convention, not a proof of runtime side.
//!
//! Because: hand-written service lists duplicate what the source states, and a
//! text scan cannot tell a declaration from a comment or string; OXC answers
//! from the AST.

use bbtree::unsync::BBTreeSet;
use oxc_ast::ast::IdentifierReference;
use oxc_ast_visit::{Visit, walk};

/// Collect the service declarations and referenced identifier names from one
/// parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> (Vec<Store::Service::Type>, BBTreeSet<String>) {
	From_With(Text, Program, crate::Fact::Kinds::Static())
}

/// Collect the service declarations and referenced identifier names from one
/// parsed program with the caller's declared fact kinds.
pub fn From_With<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],
) -> (Vec<Store::Service::Type>, BBTreeSet<String>) {
	let mut Names = Names_Collector { Names:BBTreeSet::new() };

	Names.visit_program(Program);

	(
		crate::Fact::Match::From(Text, Program, Kinds)
			.into_iter()
			.filter(|Hit| Hit.ID == "Services")
			.map(|Hit| {
				Store::Service::Type {
					Dependents:0,

					Derivation:String::from("oxc:createDecorator"),

					ID:Hit.Key,

					Line:Some(Hit.Line),

					Module:String::new(),

					Resolution:Store::Service::Resolution {
						Evidence:String::from("createDecorator('...')"),

						Key:String::from("Id"),

						Mechanism:String::from("createDecorator"),

						Module:String::from(
							"vs/platform/instantiation/common/instantiation.ts",
						),
					},

					Side:String::new(),

					SourceSha256:None,

					Symbol:Hit.Symbol,

					Type:Hit.Interface,
				}
			})
			.collect(),
		Names.Names,
	)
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
	/// The referenced identifier names seen so far.
	Names:BBTreeSet<String>,
}

impl<'a> Visit<'a> for Names_Collector {
	/// Record every identifier reference name in the program.
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		self.Names.insert(It.name.to_string());

		walk::walk_identifier_reference(self, It);
	}
}
