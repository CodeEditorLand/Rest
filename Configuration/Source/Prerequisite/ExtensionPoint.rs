//! # Prerequisite::ExtensionPoint: the extension point registry
//!
//! ## Contract
//!
//! - `Fn(Root: &Path) -> Result<Found, Vec<String>>`: walks `.ts` files below
//!   `<Root>` (excluding `.d.ts`), collects extension point names from
//!   `registerExtensionPoint` calls and resolves constant and parameter
//!   descriptors across the tree; returns names and the unresolved count.
//! - `JSON(Names: &BTreeSet<String>, Eol: &str) -> String`: renders the names
//!   as the JSON array upstream commits, using `<Eol>`.
//! - `MUST` collect from the syntax tree, not a text scan (mechanism: OXC
//!   `Visit` over each file).
//! - `MUST` count an unresolved descriptor or non-literal registration in
//!   `Found.Unresolved` rather than dropping it (mechanism: `Unresolved += 1`).
//! - Refuses a tree with no TypeScript sources as `Err(Vec<String>)`
//!   (mechanism: `Result`/`match`).
//! - Refuses a descriptor name that is not a string literal, a constant object
//!   literal, or a parameter whose call sites supply a literal or member name:
//!   it yields no name and increments `Unresolved` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not compare against the committed `extensionPoints.json`; the caller
//!   does that.
//! - A file that fails to parse is skipped; a read failure in the second pass
//!   returns an empty per-file collector.
//! - `Fn` does not validate that call-site resolution found every registration;
//!   unresolved cases are only counted.
//!
//! Cohesive mechanism: `Found`, `Fn`, `JSON`, `Collector` and the private
//! helpers share the two-pass constant and call-site resolution; splitting
//! would separate a registration from its descriptor.
//!
//! Because: a descriptor is declared in one module, registered in a second and
//! supplied by call sites in a third, so one collector spans the tree.

use std::{
	collections::{BTreeSet, HashMap},
	path::Path,
	sync::Arc,
};

use oxc_allocator::Allocator;
use oxc_ast::ast;
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;
use oxc_syntax::scope::ScopeFlags;
use rayon::prelude::*;

/// The property a descriptor names the extension point with.
const PropertyName:&str = "extensionPoint";

/// The method that registers one.
const MethodName:&str = "registerExtensionPoint";

/// What one pass found.
pub struct Found {
	/// The names it read.
	pub Names:BTreeSet<String>,

	/// Descriptors it saw but could not resolve.
	pub Unresolved:usize,
}

/// Collect every extension point name registered below `Root`.
///
/// # Errors
///
/// Returns one message when no TypeScript sources are found, and one message
/// per unreadable file in the first pass.
pub fn Fn(Root:&Path) -> Result<Found, Vec<String>> {
	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Collect(Root, &mut Files);

	if Files.is_empty() {
		return Err(vec![format!(
			"No TypeScript sources found in {}.",
			Root.display()
		)]);
	}

	Files.sort();

	// The collector owns only strings, so one instance spans every file: a
	// descriptor is declared in one module, registered in a second, and its
	// parameter is supplied by call sites in a third.
	// First pass: every object-literal constant that names an extension point,
	// by the name it is declared under. Each file is its own read and parse,
	// so the pass runs on rayon's pool and the constants are merged in sorted
	// file order.
	let Parts:Vec<Result<Vec<(String, String)>, Vec<String>>> = Files
		.par_iter()
		.map(|Each| -> Result<Vec<(String, String)>, Vec<String>> {
			let Text =
				R!(Take_Ok(std::fs::read_to_string(Each), Text, Cause, {
					return Err(vec![format!(
						"Cannot read {}: {}",
						Each.display(),
						Cause
					)]);
				}));

			let Allocator = Allocator::default();

			let Parsed =
				Parser::new(&Allocator, &Text, SourceType::ts()).parse();

			let mut Local:Vec<(String, String)> = Vec::new();

			// A file that does not parse is not a declaration site; upstream's
			// extractor reads the same tree with the same tolerance.
			if Parsed.diagnostics.has_errors() {
				return Ok(Local);
			}

			Index(&Parsed.program, &mut Local);

			Ok(Local)
		})
		.collect();

	let mut Constants:HashMap<String, String> = HashMap::new();

	for Each in Parts {
		for (Name, Value) in Each? {
			Constants.insert(Name, Value);
		}
	}

	let Shared = Arc::new(Constants);

	// Second pass: the call sites and the registrations. Each file gets its
	// own collector over the shared constants; the per-file results are
	// merged below in sorted file order, so pending registrations and call
	// argument lists keep the order the sequential pass produced.
	let Parts:Vec<Collector> = Files
		.par_iter()
		.map(|Each| {
			let mut Local = Collector {
				Constants:Arc::clone(&Shared),
				..Collector::default()
			};

			let Text = R!(Take_Ok_Or(
				std::fs::read_to_string(Each),
				Text,
				_,
				return Local
			));

			let Allocator = Allocator::default();

			let Parsed =
				Parser::new(&Allocator, &Text, SourceType::ts()).parse();

			if Parsed.diagnostics.has_errors() {
				return Local;
			}

			Local.visit_program(&Parsed.program);

			Local
		})
		.collect();

	let mut Collector =
		Collector { Constants:Arc::clone(&Shared), ..Collector::default() };

	for Part in Parts {
		Collector.Names.extend(Part.Names);

		Collector.Unresolved += Part.Unresolved;

		Collector.Pending.extend(Part.Pending);

		for (Function, Calls) in Part.Calls {
			Collector.Calls.entry(Function).or_default().extend(Calls);
		}
	}

	Collector.Resolve();

	Ok(Found { Names:Collector.Names, Unresolved:Collector.Unresolved })
}

/// The names as the JSON array upstream commits.
pub fn JSON(Names:&BTreeSet<String>, Eol:&str) -> String {
	let Body = Names
		.iter()
		.map(|Each| format!("\t\"{}\"", Each))
		.collect::<Vec<String>>()
		.join(&format!(",{Eol}"));

	format!("[{Eol}{Body}{Eol}]{Eol}")
}

/// Collect the TypeScript files below a directory.
fn Collect(Directory:&Path, Files:&mut Vec<std::path::PathBuf>) {
	let Entries = R!(Take_Ok_Or(std::fs::read_dir(Directory), Each, _, return));

	for Each in Entries.flatten() {
		let Path = Each.path();

		match Path.is_dir() {
			true => Collect(&Path, Files),

			false => {
				let Name = Path.to_string_lossy();

				if Name.ends_with(".ts") && !Name.ends_with(".d.ts") {
					Files.push(Path);
				}
			},
		}
	}
}

/// Record every constant whose object literal names an extension point.
fn Index(Program:&ast::Program<'_>, Constants:&mut Vec<(String, String)>) {
	for Each in &Program.body {
		let Declaration = match Each {
			ast::Statement::VariableDeclaration(Decl) => Some(&**Decl),

			// 0.162 split the two: `export const x = ...` is an
			// `ExportDeclaration`, and `ExportNamedDeclaration` holds only
			// specifiers (`export { x }`). Matching the old shape would have
			// silently skipped every exported descriptor.
			ast::Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					ast::Declaration::VariableDeclaration(Decl) => {
						Some(&**Decl)
					},

					_ => None,
				}
			},

			_ => None,
		};

		let Declaration = R!(Take_Some_Or(Declaration, Each, continue));

		for Each in &Declaration.declarations {
			let Name = match &Each.id {
				ast::BindingPattern::BindingIdentifier(Ident) => {
					Ident.name.to_string()
				},

				_ => continue,
			};

			let Object = match &Each.init {
				Some(ast::Expression::ObjectExpression(Object)) => Object,

				_ => continue,
			};

			match Literal(Object) {
				Some(Value) => {
					Constants.push((Name, Value));
				},

				None => {},
			}
		}
	}
}

/// The `extensionPoint` a descriptor object literal names, when it does.
fn Literal(Object:&ast::ObjectExpression<'_>) -> Option<String> {
	for Each in &Object.properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

			_ => continue,
		};

		// 0.162 made the two key arms different types - an identifier name is
		// `&str`, a string literal's value is a fallible `JSStr` - so both are
		// normalised to `String` before comparing.
		let Key = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.to_string(),

			ast::PropertyKey::StringLiteral(Text) => {
				match Text.value.as_str() {
					Some(Each) => Each.to_string(),

					// A key that is not valid UTF-8 cannot name an
					// extension point.
					None => continue,
				}
			},

			_ => continue,
		};

		if Key != PropertyName {
			continue;
		}

		match &Property.value {
			ast::Expression::StringLiteral(Text) => {
				return Text.value.as_str().map(|Each| Each.to_string());
			},

			_ => {},
		}
	}

	None
}

/// The name an argument would supply, if it is a literal or a member name.
fn Argument(Value:&ast::Argument<'_>) -> String {
	match Value {
		ast::Argument::StringLiteral(Text) => {
			R!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
		},

		// `ChatPromptFilesContribution.chatAgents` - the enum's member name is
		// the extension point name.
		ast::Argument::StaticMemberExpression(Member) => {
			Member.property.name.to_string()
		},

		_ => String::new(),
	}
}

/// The registration selection pass.
///
/// Owns only strings: the tree is walked file by file, and a registration in
/// one file can only be resolved against declarations and call sites in others.
#[derive(Default)]
struct Collector {
	Names:BTreeSet<String>,

	Unresolved:usize,

	/// Extension point names by the constant they are declared under.
	Constants:Arc<HashMap<String, String>>,

	/// The enclosing functions, innermost last: name and parameter names.
	Stack:Vec<(Option<String>, Vec<String>)>,

	/// Registrations whose name comes from a parameter: function and index.
	Pending:Vec<(String, usize)>,

	/// Arguments of every call to a named function, in call order.
	Calls:HashMap<String, Vec<Vec<String>>>,
}

impl Collector {
	/// Resolve the parameter-indirected registrations through their call sites.
	fn Resolve(&mut self) {
		for (Function, Index) in std::mem::take(&mut self.Pending) {
			let mut Resolved = false;

			match self.Calls.get(&Function) {
				Some(Calls) => {
					for Args in Calls {
						match Args.get(Index) {
							Some(Value) => {
								match !Value.is_empty() {
									true => {
										self.Names.insert(Value.clone());

										Resolved = true;
									},

									false => {},
								}
							},

							None => {},
						}
					}
				},

				None => {},
			}

			if !Resolved {
				self.Unresolved += 1;
			}
		}
	}

	/// The enclosing function's name and the index of a parameter, if any.
	fn Parameter(&self, Name:&str) -> Option<(String, usize)> {
		let (Function, Parameters) = self.Stack.last()?;

		let Function = Function.clone()?;

		let Index = Parameters.iter().position(|Each| Each == Name)?;

		Some((Function, Index))
	}

	/// Record a descriptor whose `extensionPoint` is a parameter reference.
	fn Descriptor(&mut self, Object:&ast::ObjectExpression<'_>) {
		for Each in &Object.properties {
			let Property = match Each {
				ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

				_ => continue,
			};

			let Key = match &Property.key {
				ast::PropertyKey::StaticIdentifier(Ident) => {
					Ident.name.to_string()
				},

				ast::PropertyKey::StringLiteral(Text) => {
					match Text.value.as_str() {
						Some(Each) => Each.to_string(),

						None => continue,
					}
				},

				_ => continue,
			};

			if Key != PropertyName {
				continue;
			}

			match &Property.value {
				ast::Expression::Identifier(Ident) => {
					match self.Parameter(&Ident.name) {
						Some(Each) => {
							self.Pending.push(Each);

							return;
						},

						None => {},
					}
				},

				_ => {},
			}

			self.Unresolved += 1;

			return;
		}
	}
}

impl<'a> Visit<'a> for Collector {
	fn visit_function(&mut self, It:&ast::Function<'a>, Flags:ScopeFlags) {
		let Name = It.id.as_ref().map(|Each| Each.name.to_string());

		let Parameters:Vec<String> = It
			.params
			.items
			.iter()
			.filter_map(|Each| {
				match &Each.pattern {
					ast::BindingPattern::BindingIdentifier(Ident) => {
						Some(Ident.name.to_string())
					},

					_ => None,
				}
			})
			.collect();

		self.Stack.push((Name, Parameters));

		walk::walk_function(self, It, Flags);

		self.Stack.pop();
	}

	fn visit_call_expression(&mut self, It:&ast::CallExpression<'a>) {
		// Every call to a named function is recorded, because a registration
		// may take its name from a parameter supplied here.
		match &It.callee {
			ast::Expression::Identifier(Callee) => {
				let Args:Vec<String> =
					It.arguments.iter().map(Argument).collect();

				self.Calls
					.entry(Callee.name.to_string())
					.or_default()
					.push(Args);
			},

			_ => {},
		}

		let Registers = match &It.callee {
			ast::Expression::StaticMemberExpression(Member) => {
				Member.property.name == MethodName
			},

			_ => false,
		};

		if Registers {
			match It.arguments.first() {
				Some(ast::Argument::ObjectExpression(Object)) => {
					match Literal(Object) {
						Some(Each) => {
							self.Names.insert(Each);
						},

						// The descriptor is inline but its name is not a
						// literal - it may be a parameter of this function.
						None => {
							self.Descriptor(Object);
						},
					}
				},

				// A descriptor declared as a constant anywhere in the tree.
				Some(ast::Argument::Identifier(Ident)) => {
					let Name = Ident.name.to_string();

					match self.Constants.get(&Name) {
						Some(Each) => {
							self.Names.insert(Each.clone());
						},

						// Imported from outside the walked tree, or built at
						// runtime: recorded, not guessed.
						None => {
							self.Unresolved += 1;
						},
					}
				},

				Some(_) => {
					self.Unresolved += 1;
				},

				None => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}
