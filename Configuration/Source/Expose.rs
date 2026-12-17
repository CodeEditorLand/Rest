//! # Expose: hand the workbench's services to the shell
//!
//! ## What this is
//!
//! Adds the two lines that let the shell reach the workbench's
//! `IInstantiationService` and `IWorkbench` once they exist: one import and one
//! call in each of the three modules that create them.
//!
//! ## Why it exists
//!
//! Stock VS Code keeps the instantiation service inside `BrowserMain.open()`
//! and completes `workbenchPromise` with the `IWorkbench` facade, which omits
//! direct service access. There is no public API to reach either from outside,
//! so the compiled modules are patched - narrowly, additively, and
//! idempotently.
//!
//! Ported from Output's `Plugin/Transform/Expose/Workbench/Accessor.ts`, which
//! found its anchors by string markers (`const instantiationService =
//! workbench.startup();`, `workbenchPromise.complete(workbench);`). That is the
//! anti-pattern this port removes: a marker matches inside a comment or a
//! string, breaks when the emitter reformats, and cannot tell a call statement
//! from a mention of one. Here the anchors are AST nodes - an import whose
//! source is the module's own anchor import, a declarator whose name is
//! `instantiationService` initialised by `workbench.startup()`, and a call
//! whose callee property is `complete` with `workbench` as its argument.
//!
//! ## What it refuses
//!
//! - A second application: the presence of the injected symbol short-circuits.
//! - A guessed anchor: a module whose anchor node is absent is returned
//!   unchanged rather than patched at a nearby string.
//!
//! ## Schema index
//!
//! `Expose` declares the operation and its one relation, the anchor list.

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

/// The symbol the injection introduces, used as the idempotence marker.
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

		Startup:None,

		Ready:None,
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
	Desktop:bool,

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
