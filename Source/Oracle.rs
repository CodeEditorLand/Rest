//! # Oracle: the upstream declaration surface, read from pinned source
//!
//! ## What this is
//!
//! `Report` is what one upstream protocol module declares: the proxy
//! identifiers its actor contexts bind, the shape interface each proxy names,
//! and the method signatures that shape carries - its own members plus every
//! member inherited from a base declared in the same file. Every declaration
//! carries `Evidence`: the file's SHA-256, the UTF-8 byte range of the
//! declaration, its line range, and the SHA-256 of the exact bytes that range
//! covers.
//!
//! ## Why it exists
//!
//! Maintain has to know what an upstream operation requires before it can judge
//! a Land realization against it, and a name list is not a requirement. The
//! pinned protocol module declares 172 proxies over roughly a thousand
//! operations; reading them by hand is what this programme exists to stop
//! doing, and matching them by spelling is how an obligation quietly
//! disappears. `Fn` answers with spans, so a consumer re-reads the bytes and
//! checks the claim instead of trusting it.
//!
//! The TypeScript reference oracle this replaces stopped at each interface's
//! own members and reported "inherited members require semantic resolution" for
//! the 82 shapes carrying a heritage clause. All 81 of those clauses are
//! `extends IDisposable`, so the gap was one method wide and the report could
//! not say which one. Here a base declared in the same file is resolved and its
//! members are marked `Inherited`; a base that is not is named in `Unresolved`.
//! The obligation reads `IDisposable`, not a sentence about resolution.
//!
//! ## What it refuses
//!
//! - A source that does not parse: the diagnostics are returned, never a
//!   partial report.
//! - A proxy property that is not `createProxyIdentifier<Shape>('Name')` with
//!   exactly one string argument and one type argument: the module's shape
//!   changed, and guessing past it would invent an actor.
//! - A shape interface declared twice: refused as ambiguous rather than taking
//!   the first declaration.
//! - A heritage clause whose base is declared in another file: named in
//!   `Unresolved` and left unresolved, because resolving it by spelling is the
//!   guess this module exists to prevent.
//! - An actor context that is absent or not an object literal: refused, because
//!   an empty actor list would read as "the module declares no proxies".
//!
//! Implementation detail: the text is parsed once and dropped inside `Fn`, so
//! the report owns only strings and numbers and nothing borrows the allocator.
//! A signature without a return type is recorded with `Returns: None` rather
//! than inferred - an inferred type is a claim about semantics, which is level
//! two and not what this answers.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	BindingPattern,
	Expression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
	TSInterfaceDeclaration,
	TSSignature,
	TSType,
	TSTypeName,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// The report's schema name. Bumped when a consumer must change.
pub const Schema:&str = "NEIL.Oracle/1";

/// What the report observed, and how far it got.
pub const Observed:&str = "ObservedSyntaxPlusSameFileHeritage";

/// A declaration's position in a pinned source, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
	pub Repository:String,

	pub Revision:String,

	pub Path:String,

	pub SourceSha256:String,

	pub StartByte:u32,

	pub EndByte:u32,

	pub StartLine:u32,

	pub EndLine:u32,

	pub SpanSha256:String,
}

/// One parameter of a declared operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parameter {
	pub Name:String,

	pub Type:Option<String>,

	pub Optional:bool,

	pub Rest:bool,

	pub Default:Option<String>,
}

/// Where a signature came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Coverage {
	/// Declared on the shape itself.
	Declared,

	/// Inherited from a base declared in the same file.
	Inherited,
}

/// One declared operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Signature {
	pub Name:String,

	pub Parameters:Vec<Parameter>,

	pub Returns:Option<String>,

	pub Evidence:Evidence,

	pub Coverage:Coverage,
}

/// One proxy identifier and the operation surface behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Actor {
	pub Context:String,

	pub Property:String,

	pub Proxy:String,

	pub Shape:String,

	pub Evidence:Evidence,

	pub Methods:Vec<Signature>,

	/// Direct heritage names, in declaration order.
	pub Heritage:Vec<String>,

	/// What could not be resolved, named rather than described.
	pub Unresolved:Vec<String>,
}

/// One source the report read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
	pub Path:String,

	pub Sha256:String,
}

/// Everything one pinned module declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
	pub Schema:String,

	pub Revision:String,

	pub Status:String,

	pub Sources:Vec<Source>,

	pub Actors:Vec<Actor>,

	pub Demands:Vec<String>,
}

/// The text, its identity, and the offsets evidence is measured in.
struct Sheet<'a> {
	Text:&'a str,

	Path:&'a str,

	Revision:&'a str,

	Digest:String,
}

impl Sheet<'_> {
	/// The evidence for one span of this sheet.
	fn Record(&self, Span:Span) -> Evidence {
		let Body = Slice(self.Text, Span);

		Evidence {
			Repository:"microsoft/vscode".to_string(),

			Revision:self.Revision.to_string(),

			Path:self.Path.to_string(),

			SourceSha256:self.Digest.clone(),

			StartByte:Span.start,

			EndByte:Span.end,

			StartLine:LineOf(self.Text, Span.start),

			EndLine:LineOf(self.Text, Span.end),

			SpanSha256:Hash(Body.as_bytes()),
		}
	}
}

/// Read one pinned module and answer what it declares.
pub fn Fn(Text:&str, Path:&str, Revision:&str) -> Result<Report, String> {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Text, SourceType::ts()).parse();

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			let Errors:Vec<String> = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect();

			return Err(format!("{}: parse diagnostics: {:?}", Path, Errors));
		},
	}

	let Program = Parsed.program;

	let Sheet = Sheet { Text, Path, Revision, Digest:Hash(Text.as_bytes()) };

	let mut Declared:Vec<(&str, &TSInterfaceDeclaration)> = Vec::new();

	for Each in &Program.body {
		let Interface = match Each {
			Statement::TSInterfaceDeclaration(It) => It,

			_ => {
				continue;
			},
		};

		let Name = Interface.id.name.as_str();

		match Declared.iter().any(|(Existing, _)| *Existing == Name) {
			true => {
				return Err(format!(
					"{}: interface {} declared twice",
					Path, Name
				));
			},

			false => {},
		}

		Declared.push((Name, Interface));
	}

	let mut Actors:Vec<Actor> = Vec::new();

	for Context in ["MainContext", "ExtHostContext"] {
		let mut Present = false;

		for Each in &Program.body {
			let Declaration = match Each {
				Statement::VariableDeclaration(It) => It,

				_ => {
					continue;
				},
			};

			for Declarator in &Declaration.declarations {
				let Name = match &Declarator.id {
					BindingPattern::BindingIdentifier(It) => It.name.as_str(),

					_ => {
						continue;
					},
				};

				match Name == Context {
					false => {
						continue;
					},

					true => {},
				}

				let Object = match &Declarator.init {
					Some(Expression::ObjectExpression(It)) => It,

					_ => {
						return Err(format!(
							"{}: {} has no object literal initializer",
							Path, Context
						));
					},
				};

				Present = true;

				for Property in &Object.properties {
					Actors.push(Actor::Fn(
						&Sheet, Property, Context, Path, &Declared,
					)?);
				}
			}
		}

		match Present {
			true => {},

			false => {
				return Err(format!("{}: {} not declared", Path, Context));
			},
		}
	}

	let mut Demands:Vec<String> = Vec::new();

	Demands.push(
		"Resolve imported and inherited symbols across module boundaries"
			.to_string(),
	);

	Demands.push(
		"Extract guards, ownership, cancellation and behavioural evidence"
			.to_string(),
	);

	Demands.push(
		"Do not treat this report as a Plan or as a qualification".to_string(),
	);

	Ok(Report {
		Schema:Schema.to_string(),

		Revision:Revision.to_string(),

		Status:Observed.to_string(),

		Sources:vec![Source {
			Path:Path.to_string(),

			Sha256:Sheet.Digest.clone(),
		}],

		Actors,

		Demands,
	})
}

impl Actor {
	/// Read one proxy declaration into an actor.
	fn Fn(
		Sheet:&Sheet,
		Property:&ObjectPropertyKind,
		Context:&str,
		Path:&str,
		Declared:&[(&str, &TSInterfaceDeclaration)],
	) -> Result<Actor, String> {
		let Entry = match Property {
			ObjectPropertyKind::ObjectProperty(It) => It,

			_ => {
				return Err(format!(
					"{}: {} has a non-property member",
					Path, Context
				));
			},
		};

		let PropertyName = match &Entry.key {
			PropertyKey::StaticIdentifier(It) => It.name.to_string(),

			_ => {
				return Err(format!(
					"{}: {} has a computed property name",
					Path, Context
				));
			},
		};

		let Call = match &Entry.value {
			Expression::CallExpression(It) => It,

			_ => {
				return Err(format!(
					"{}: {}.{} is not a call expression",
					Path, Context, PropertyName
				));
			},
		};

		let Callee = match &Call.callee {
			Expression::Identifier(It) => It.name.as_str(),

			_ => {
				return Err(format!(
					"{}: {}.{} is not a proxy declaration",
					Path, Context, PropertyName
				));
			},
		};

		match Callee == "createProxyIdentifier" {
			false => {
				return Err(format!(
					"{}: {}.{} calls {}, not createProxyIdentifier",
					Path, Context, PropertyName, Callee
				));
			},

			true => {},
		}

		match Call.arguments.len() == 1 {
			true => {},

			false => {
				return Err(format!(
					"{}: {}.{} passes {} arguments",
					Path,
					Context,
					PropertyName,
					Call.arguments.len()
				));
			},
		}

		let Proxy = match &Call.arguments[0] {
			Argument::StringLiteral(It) => {
				It.value.as_str().unwrap_or("").to_string()
			},

			_ => {
				return Err(format!(
					"{}: {}.{} names no proxy string",
					Path, Context, PropertyName
				));
			},
		};

		let Shape = match &Call.type_arguments {
			Some(It) => {
				match It.params.first() {
					Some(TSType::TSTypeReference(Inner)) => {
						match &Inner.type_name {
							TSTypeName::IdentifierReference(Leaf) => {
								Leaf.name.to_string()
							},

							_ => {
								return Err(format!(
									"{}: {}.{} names a qualified shape",
									Path, Context, PropertyName
								));
							},
						}
					},

					_ => {
						return Err(format!(
							"{}: {}.{} has no type argument",
							Path, Context, PropertyName
						));
					},
				}
			},

			None => {
				return Err(format!(
					"{}: {}.{} has no type arguments",
					Path, Context, PropertyName
				));
			},
		};

		let mut Methods:Vec<Signature> = Vec::new();

		let mut Heritage:Vec<String> = Vec::new();

		let mut Unresolved:Vec<String> = Vec::new();

		let mut Matched:Option<&TSInterfaceDeclaration> = None;

		for (Name, Interface) in Declared {
			match *Name == Shape.as_str() {
				true => {
					Matched = Some(*Interface);
				},

				false => {},
			}
		}

		match Matched {
			Some(Interface) => {
				for Each in &Interface.extends {
					match &Each.type_name {
						TSTypeName::IdentifierReference(It) => {
							Heritage.push(It.name.to_string());
						},

						_ => {
							Unresolved.push(
								"heritage clause is qualified".to_string(),
							);
						},
					}
				}

				Members(
					Sheet,
					Interface,
					Declared,
					&mut Methods,
					&mut Unresolved,
					0,
				);
			},

			None => {
				Unresolved
					.push(format!("shape {} not declared in this file", Shape));
			},
		}

		Ok(Actor {
			Context:Context.to_string(),

			Property:PropertyName,

			Proxy,

			Shape,

			Evidence:Sheet.Record(Entry.span),

			Methods,

			Heritage,

			Unresolved,
		})
	}
}

/// Collect one interface's methods, then its same-file bases' methods.
fn Members(
	Sheet:&Sheet,
	Interface:&TSInterfaceDeclaration,
	Declared:&[(&str, &TSInterfaceDeclaration)],
	Methods:&mut Vec<Signature>,
	Unresolved:&mut Vec<String>,
	Depth:u32,
) {
	for Member in &Interface.body.body {
		let Method = match Member {
			TSSignature::TSMethodSignature(It) => It,

			_ => {
				continue;
			},
		};

		let Name = match &Method.key {
			PropertyKey::StaticIdentifier(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		let mut Parameters:Vec<Parameter> = Vec::new();

		for Each in &Method.params.items {
			Parameters.push(Parameter {
				Name:PatternName(Sheet.Text, &Each.pattern),

				Type:Each.type_annotation.as_ref().map(|It| {
					Slice(Sheet.Text, It.type_annotation.span()).to_string()
				}),

				Optional:Each.optional,

				Rest:false,

				Default:Each
					.initializer
					.as_ref()
					.map(|It| Slice(Sheet.Text, It.span()).to_string()),
			});
		}

		match &Method.params.rest {
			Some(It) => {
				Parameters.push(Parameter {
					Name:Slice(Sheet.Text, It.rest.span()).to_string(),

					Type:It.type_annotation.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),

					Optional:false,

					Rest:true,

					Default:None,
				});
			},

			None => {},
		}

		Methods.push(Signature {
			Name,

			Parameters,

			Returns:Method.return_type.as_ref().map(|It| {
				Slice(Sheet.Text, It.type_annotation.span()).to_string()
			}),

			Evidence:Sheet.Record(Method.span),

			Coverage:Coverage::Declared,
		});
	}

	for Each in &Interface.extends {
		let Base = match &Each.type_name {
			TSTypeName::IdentifierReference(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		match Depth >= 8 {
			true => {
				Unresolved
					.push(format!("heritage depth limit reached at {}", Base));

				continue;
			},

			false => {},
		}

		let mut Target:Option<&TSInterfaceDeclaration> = None;

		for (Name, Interface) in Declared {
			match *Name == Base.as_str() {
				true => {
					Target = Some(*Interface);
				},

				false => {},
			}
		}

		match Target {
			Some(It) => {
				let Before = Methods.len();

				Members(Sheet, It, Declared, Methods, Unresolved, Depth + 1);

				for Each in Methods.iter_mut().skip(Before) {
					Each.Coverage = Coverage::Inherited;
				}
			},

			None => {
				Unresolved.push(format!(
					"heritage {} not declared in this file",
					Base
				));
			},
		}
	}
}

/// A binding pattern's name, or its source text when it is not an identifier.
fn PatternName(Text:&str, Pattern:&BindingPattern) -> String {
	match Pattern {
		BindingPattern::BindingIdentifier(It) => It.name.to_string(),

		_ => Slice(Text, Pattern.span()).to_string(),
	}
}

/// The exact bytes of a span, empty when the span is not on a boundary.
fn Slice<'a>(Text:&'a str, Span:Span) -> &'a str {
	match Text.get(Span.start as usize..Span.end as usize) {
		Some(It) => It,

		None => "",
	}
}

/// The one-based line a byte offset falls on.
fn LineOf(Text:&str, At:u32) -> u32 {
	let Index = (At as usize).min(Text.len());

	let mut Line = 1u32;

	for Each in Text.as_bytes()[..Index].iter() {
		match *Each {
			b'\n' => {
				Line += 1;
			},

			_ => {},
		}
	}

	Line
}

/// The lowercase hex SHA-256 of these bytes.
fn Hash(Bytes:&[u8]) -> String {
	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	hex::encode(Hasher.finalize())
}
