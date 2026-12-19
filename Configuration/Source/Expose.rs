//! # Expose: hand the workbench's services to the shell
//!
//! ## Contract
//!
//! - `Outcome`: `Rewritten(String)` when a module was patched, `Unchanged` when
//!   it was already injected, unanchored or unparseable.
//! - `Marker`: the text marker the injection adds (`CELExposeAccessor`), used
//!   to detect a module already patched.
//! - `Fn(<Text>, <Path>) -> Outcome`: patches one of the three
//!   workbench-creating modules (`web.main.js`, `web.factory.js`,
//!   `desktop.main.js`) by inserting the accessor import and call after the
//!   anchor nodes.
//! - `MUST NOT` patch twice: a text containing `Marker` is `Unchanged`
//!   (mechanism: `Text.contains`).
//! - `MUST NOT` guess an anchor: a module without the expected import or
//!   startup/complete node is returned `Unchanged` (mechanism:
//!   `Option`/`match`).
//! - `MUST` insert edits back to front so earlier offsets stay valid
//!   (mechanism: descending sort).
//!
//! ## Limits
//!
//! - Modules whose path does not end in one of the three names, and texts that
//!   fail to parse, are returned `Unchanged` without diagnostics.
//! - Anchors are AST nodes: an import of `/nls.js` or `../../nls.js` for
//!   desktop, an import ending `performance.js` for web, a declarator named
//!   `instantiationService` initialised by a `startup()` call, and a call to
//!   `complete` with a `workbench` argument; a renamed anchor is not followed.
//! - The injected import binds only `ExposeAccessor as __CEL_ExposeAccessor`;
//!   the factory branch calls `__CEL_OnWorkbenchReady`, which this injection
//!   does not define or import.
//!
//! Because: stock VS Code keeps the instantiation service inside
//! `BrowserMain.open()` and completes `workbenchPromise` with the `IWorkbench`
//! facade, so the compiled modules are patched narrowly and idempotently.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	CallExpression,
	Expression,
	ImportDeclaration,
	Statement,
	VariableDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

/// What happened to one module.
pub enum Outcome {
	/// The module was patched.
	Rewritten(String),

	/// The module already carried the injection, or had no anchor.
	Unchanged,
}

/// The text marker the injection adds (`CELExposeAccessor`), used to detect a
/// module already patched.
pub const Marker:&str = "CELExposeAccessor";

/// Patch one module, if it is one of the three that create a workbench.
pub fn Fn(Text:&str, Path:&str) -> Outcome {
	match Text.contains(Marker) {
		true => {
			return Outcome::Unchanged;
		},

		false => {},
	}

	let Web =
		Path.ends_with("/web.main.js") || Path.ends_with("/web.factory.js");

	let Desktop = Path.ends_with("/desktop.main.js");

	if !Web && !Desktop {
		return Outcome::Unchanged;
	}

	let Allocator = Allocator::default();

	let Parsed =
		Parser::new(&Allocator, Text, crate::Classify::SourceType::Fn(Path))
			.parse();

	if !Parsed.diagnostics.is_empty() {
		return Outcome::Unchanged;
	}

	let mut Finder = Anchors {
		Desktop,

		Factory:Path.ends_with("/web.factory.js"),

		Import:None,

		Ready:None,

		Startup:None,
	};

	Finder.visit_program(&Parsed.program);

	let (Import, Injection) = match Finder.Import {
		Some(At) => {
			(
				At,
				match Finder.Desktop {
					true => {
						"\nimport { ExposeAccessor as __CEL_ExposeAccessor } \
						 from '../browser/CELExposeAccessor.js';"
					},

					false => {
						"\nimport { ExposeAccessor as __CEL_ExposeAccessor } \
						 from './CELExposeAccessor.js';"
					},
				},
			)
		},

		None => {
			return Outcome::Unchanged;
		},
	};

	// Insertions run back to front so every offset stays valid.
	let mut Edits:Vec<(usize, &'static str)> = vec![(Import, Injection)];

	match (Finder.Factory, Finder.Ready, Finder.Startup) {
		(true, Some(At), _) => {
			Edits.push((At, "\n        __CEL_OnWorkbenchReady(workbench);"));
		},

		(false, _, Some(At)) => {
			Edits.push((
				At,
				"\n        __CEL_ExposeAccessor(instantiationService);",
			));
		},

		_ => {
			return Outcome::Unchanged;
		},
	}

	Edits.sort_by(|Left, Right| Right.0.cmp(&Left.0));

	let mut Out = Text.to_string();

	for (At, Text) in Edits {
		Out.insert_str(At, Text);
	}

	Outcome::Rewritten(Out)
}

/// Finds the three anchors in one module.
struct Anchors {
	/// Whether the module is `desktop.main.js`.
	Desktop:bool,

	/// Whether the module is `web.factory.js`.
	Factory:bool,

	/// End of the import the injected import follows.
	Import:Option<usize>,

	/// End of `const instantiationService = workbench.startup();`
	Startup:Option<usize>,

	/// End of `workbenchPromise.complete(workbench);`
	Ready:Option<usize>,
}

impl<'a> Visit<'a> for Anchors {
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		let Source = R!(It.source.value.as_str() |> Default);

		let Anchor = match self.Desktop {
			true => Source.ends_with("/nls.js") || Source == "../../nls.js",

			false => Source.ends_with("performance.js"),
		};

		if Anchor && self.Import.is_none() {
			self.Import = Some(It.span.end as usize);
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_variable_declaration(&mut self, It:&VariableDeclaration<'a>) {
		if self.Startup.is_none() {
			let Matches = It.declarations.iter().any(|Each| {
				let Named = Each
					.id
					.get_identifier_name()
					.map(|Each| Each.as_str() == "instantiationService")
					.unwrap_or(false);

				let Startup = match &Each.init {
					Some(Expression::CallExpression(Each)) => {
						Property(&Each.callee).as_deref() == Some("startup")
					},

					_ => false,
				};

				Named && Startup
			});

			if Matches {
				self.Startup = Some(It.span.end as usize);
			}
		}

		walk::walk_variable_declaration(self, It);
	}

	fn visit_expression_statement(
		&mut self,

		It:&oxc_ast::ast::ExpressionStatement<'a>,
	) {
		if self.Ready.is_none() {
			match &It.expression {
				Expression::CallExpression(Each) => {
					let Completes =
						Property(&Each.callee).as_deref() == Some("complete");

					let Argument = Each.arguments.iter().any(|Each| {
						matches!(Each, Argument::Identifier(Each) if Each.name.as_str() == "workbench")
					});

					if Completes && Argument {
						self.Ready = Some(It.span.end as usize);
					}
				},

				_ => {},
			}
		}

		walk::walk_expression_statement(self, It);
	}
}

/// The property name of a member-call callee, when it has one.
fn Property(Callee:&Expression) -> Option<String> {
	match Callee {
		Expression::StaticMemberExpression(Each) => {
			Some(Each.property.name.as_str().to_string())
		},

		_ => None,
	}
}
