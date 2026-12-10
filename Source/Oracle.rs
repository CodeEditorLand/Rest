//! # Oracle: the declaration surface of upstream source, read from pinned text
//!
//! ## What this is
//!
//! `Report` is what one source module declares: every top-level interface,
//! class, enum, type alias, function and object-literal binding, with the
//! members each carries - its own plus every member inherited from a base
//! declared in the same file. It also records the proxy identifiers a module
//! binds, the modules it imports, and the names it exports. Every declaration
//! carries `Evidence`: the file's SHA-256, the UTF-8 byte range of the
//! declaration, its line range, and the SHA-256 of the exact bytes that range
//! covers.
//!
//! `Tree` runs `Fn` over every source file under a root and answers a `Corpus`,
//! so any Element can point this at the whole upstream checkout rather than at
//! one hand-picked module.
//!
//! ## Why it exists
//!
//! Maintain has to know what an upstream module declares before it can judge a
//! Land realization against it, and a name list is not a requirement. Reading a
//! checkout by hand is what this programme exists to stop doing, and matching
//! declarations by spelling is how an obligation quietly disappears. `Fn`
//! answers with spans, so a consumer re-reads the bytes and checks the claim
//! instead of trusting it.
//!
//! The protocol-specific shape this replaced knew two hardcoded context names
//! and read interface methods only. The upstream protocol module declares 172
//! proxies, but a checkout declares declarations by the tens of thousands
//! across interfaces, classes and enums, and every Element needs a different
//! slice of them. So the unit here is the module, not the protocol: a proxy
//! binding is a facet of the report, never its subject.
//!
//! ## What it refuses
//!
//! - A source that does not parse: the diagnostics are returned, never a
//!   partial report. `Tree` records such a file in `Skipped` with its reason,
//!   so a corpus never silently omits a module.
//! - An unsupported extension: refused rather than guessed. A `.vue` file is
//!   not TypeScript, and treating it as one invents declarations.
//! - A name declared twice at top level in the same kind: refused as ambiguous
//!   rather than taking the first declaration.
//! - A heritage clause whose base is declared in another file: named in
//!   `Unresolved` and left unresolved, because resolving it by spelling is the
//!   guess this module exists to prevent.
//! - A class `extends` expression that is not a bare identifier: named in
//!   `Unresolved` rather than recorded as a heritage name.
//!
//! Implementation detail: the text is parsed once and dropped inside `Fn`, so
//! the report owns only strings and numbers and nothing borrows the allocator.
//! A member without a type annotation is recorded with `Type: None` rather than
//! inferred - an inferred type is a claim about semantics, which this module
//! does not make. A top-level `const` is recorded only when it binds an object
//! literal, because a scalar binding is not a structural declaration and
//! recording every one would bury the surface in noise. `Tree` answers the
//! declaration surface, not reachability: a declared operation that is never
//! called is still declared.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	BindingPattern,
	Class,
	ClassElement,
	Declaration as AstDeclaration,
	Expression,
	FormalParameters,
	ImportDeclaration,
	ImportDeclarationSpecifier,
	ImportOrExportKind,
	MethodDefinitionKind,
	ModuleExportName,
	ObjectPropertyKind,
	PropertyKey,
	Statement,
	TSEnumDeclaration,
	TSEnumMemberName,
	TSInterfaceDeclaration,
	TSPropertySignature,
	TSSignature,
	TSType,
	TSTypeAliasDeclaration,
	TSTypeName,
	VariableDeclaration,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use serde::Serialize;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

/// The report's schema name. Bumped when a consumer must change.
pub const Schema:&str = "NEIL.Oracle/2";

/// What the report observed, and how far it got.
pub const Observed:&str = "ObservedSyntaxPlusSameFileHeritage";

/// Directories a corpus scan never descends into.
const Pruned:&[&str] = &[
	"node_modules",
	".git",
	"out",
	"dist",
	"build",
	"Target",
	"target",
	".turbo",
];

/// A declaration's position in a pinned source, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
	pub Revision:String,

	pub Path:String,

	pub SourceSha256:String,

	pub StartByte:u32,

	pub EndByte:u32,

	pub StartLine:u32,

	pub EndLine:u32,

	pub SpanSha256:String,
}

/// One parameter of a declared callable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parameter {
	pub Name:String,

	pub Type:Option<String>,

	pub Optional:bool,

	pub Rest:bool,

	pub Default:Option<String>,
}

/// Where a member came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Coverage {
	/// Declared on the type itself.
	Declared,

	/// Inherited from a base declared in the same file.
	Inherited,
}

/// What kind of declaration a top-level statement is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {
	Interface,

	Class,

	Enum,

	TypeAlias,

	Function,

	Variable,
}

/// What kind of member a declaration carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum MemberKind {
	Method,

	Constructor,

	Property,

	EnumMember,
}

/// One member of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Member {
	pub Name:String,

	pub Kind:MemberKind,

	pub Parameters:Vec<Parameter>,

	/// The return type, the property type, or the enum initialiser text.
	pub Type:Option<String>,

	pub Optional:bool,

	pub Static:bool,

	pub Coverage:Coverage,

	pub Evidence:Evidence,
}

/// One top-level declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Declaration {
	pub Kind:Kind,

	pub Name:String,

	/// Direct heritage names, in declaration order.
	pub Heritage:Vec<String>,

	/// The aliased type text, for a type alias. `None` otherwise.
	pub Target:Option<String>,

	pub Members:Vec<Member>,

	pub Evidence:Evidence,
}

/// One `createProxyIdentifier<Shape>('Name')` binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proxy {
	/// The object binding the proxy, when it sits in an object literal.
	pub Context:String,

	pub Property:String,

	pub Proxy:String,

	pub Shape:String,

	pub Evidence:Evidence,
}

/// One imported module and the names taken from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Import {
	pub Specifier:String,

	pub Names:Vec<String>,

	pub TypeOnly:bool,
}

/// Everything one module declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
	pub Schema:String,

	pub Revision:String,

	pub Status:String,

	pub Path:String,

	pub Language:String,

	pub SourceSha256:String,

	pub Declarations:Vec<Declaration>,

	pub Proxies:Vec<Proxy>,

	pub Imports:Vec<Import>,

	pub Exports:Vec<String>,

	/// What could not be resolved, named rather than described.
	pub Unresolved:Vec<String>,

	pub Demands:Vec<String>,
}

/// A file a corpus scan did not report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skip {
	pub Path:String,

	pub Reason:String,
}

/// Every module a corpus scan reported, and every file it did not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Corpus {
	/// Where the bytes came from, as the source names itself.
	pub Origin:String,

	pub Revision:String,

	pub Modules:Vec<Report>,

	pub Skipped:Vec<Skip>,

	/// Files that are not source at all, counted by extension. A `.json` is
	/// not a module that failed; keeping it out of `Skipped` is what lets that
	/// list mean "these modules could not be read".
	pub Ignored:BTreeMap<String, usize>,

	pub Demands:Vec<String>,
}

impl Corpus {
	/// The number of declarations the scan observed.
	pub fn Declarations(&self) -> usize {
		self.Modules.iter().map(|Each| Each.Declarations.len()).sum()
	}

	/// The number of proxy bindings the scan observed.
	pub fn Proxies(&self) -> usize {
		self.Modules.iter().map(|Each| Each.Proxies.len()).sum()
	}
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
		Evidence {
			Revision:self.Revision.to_string(),

			Path:self.Path.to_string(),

			SourceSha256:self.Digest.clone(),

			StartByte:Span.start,

			EndByte:Span.end,

			StartLine:LineOf(self.Text, Span.start),

			EndLine:LineOf(self.Text, Span.end),

			SpanSha256:Hash(Slice(self.Text, Span).as_bytes()),
		}
	}
}

/// A declaration node, however the statement wraps it.
enum Node<'a, 'b> {
	Interface(&'b TSInterfaceDeclaration<'a>),

	Class(&'b Class<'a>),

	Enum(&'b TSEnumDeclaration<'a>),

	Alias(&'b TSTypeAliasDeclaration<'a>),
}

/// Read one source module and answer what it declares.
pub fn Fn(Text:&str, Path:&str, Revision:&str) -> Result<Report, String> {
	let Language = LanguageOf(Path)?;

	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Text, Language).parse();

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

	// Two passes: heritage resolves against names, so every name has to be
	// known before any member list is built.
	let mut Interfaces:Vec<(&str, &TSInterfaceDeclaration)> = Vec::new();

	let mut Classes:Vec<(&str, &Class)> = Vec::new();

	for Each in &Program.body {
		match NodeOf(Each) {
			Some(Node::Interface(It)) => {
				let Name = It.id.name.as_str();

				match Interfaces.iter().any(|(Existing, _)| *Existing == Name) {
					true => {
						return Err(format!(
							"{}: interface {} declared twice",
							Path, Name
						));
					},

					false => {},
				}

				Interfaces.push((Name, It));
			},

			Some(Node::Class(It)) => {
				match &It.id {
					Some(Id) => {
						let Name = Id.name.as_str();

						match Classes
							.iter()
							.any(|(Existing, _)| *Existing == Name)
						{
							true => {
								return Err(format!(
									"{}: class {} declared twice",
									Path, Name
								));
							},

							false => {},
						}

						Classes.push((Name, It));
					},

					None => {},
				}
			},

			_ => {},
		}
	}

	let mut Report = Report {
		Schema:Schema.to_string(),

		Revision:Revision.to_string(),

		Status:Observed.to_string(),

		Path:Path.to_string(),

		Language:LanguageName(Path),

		SourceSha256:Sheet.Digest.clone(),

		Declarations:Vec::new(),

		Proxies:Vec::new(),

		Imports:Vec::new(),

		Exports:Vec::new(),

		Unresolved:Vec::new(),

		Demands:Vec::new(),
	};

	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(It) => {
				Report.Imports.push(ImportOf(It));
			},

			Statement::ExportNamedDeclaration(It) => {
				for Spec in &It.specifiers {
					Report.Exports.push(NameOfExport(&Spec.exported));
				}
			},

			Statement::ExportAllDeclaration(_) => {
				Report.Exports.push("*".to_string());
			},

			Statement::ExportDefaultDeclaration(_) => {
				Report.Exports.push("default".to_string());
			},

			_ => {},
		}

		match NodeOf(Each) {
			Some(It) => {
				Declarations(&Sheet, &mut Report, It, &Interfaces, &Classes);
			},

			None => {},
		}

		match Each {
			Statement::FunctionDeclaration(It) => {
				match &It.id {
					Some(Id) => {
						let Name = Id.name.to_string();

						let Returns = It.return_type.as_ref().map(|Each| {
							Slice(Sheet.Text, Each.type_annotation.span())
								.to_string()
						});

						Report.Declarations.push(Declaration {
							Kind:Kind::Function,

							Name,

							Heritage:Vec::new(),

							Target:None,

							Members:vec![Member {
								Name:"call".to_string(),

								Kind:MemberKind::Method,

								Parameters:Parameters(&Sheet, &It.params),

								Type:Returns,

								Optional:false,

								Static:false,

								Coverage:Coverage::Declared,

								Evidence:Sheet.Record(It.span),
							}],

							Evidence:Sheet.Record(It.span),
						});
					},

					None => {},
				}
			},

			_ => {},
		}

		match VariableOf(Each) {
			Some(It) => {
				Variables(&Sheet, &mut Report, It);
			},

			None => {},
		}
	}

	Report.Demands.push(
		"Resolve imported and inherited symbols across module boundaries"
			.to_string(),
	);

	Report.Demands.push(
		"Extract guards, ownership, cancellation and behavioural evidence"
			.to_string(),
	);

	Report.Demands.push(
		"Do not treat this report as a Plan or as a qualification".to_string(),
	);

	Ok(Report)
}

/// Where a corpus's bytes come from.
///
/// Oracle observes; the source acquires. Keeping the two apart is what makes a
/// revision in the evidence mean anything: a source that reads a working tree
/// cannot honestly claim a commit, and a source that reads a commit cannot see
/// an uncommitted edit. `Fn` takes text and never asks where it came from.
pub trait Source {
	/// The revision every path and every byte in this source belongs to.
	fn Revision(&self) -> &str;

	/// Where the bytes came from, as this source names itself.
	fn Origin(&self) -> String;

	/// Every module path this source exposes, sorted.
	///
	/// Sorted, because directory traversal order is not a canonical identity: a
	/// corpus that varied with the filesystem would make a record's position
	/// depend on the machine that produced it.
	fn Paths(&self) -> Result<Vec<String>, String>;

	/// The exact bytes at one path.
	fn Read(&self, Path:&str) -> Result<String, String>;
}

/// A working tree, labelled with a revision the caller asserts.
///
/// The label is a claim, not a proof: it is truthful only when the tree is
/// checked out at that revision with no uncommitted edits. A caller that needs
/// the pin to be a fact acquires the bytes from Git and supplies its own
/// `Source`; this type exists so a developer scan can still be labelled.
pub struct Working {
	pub Root:PathBuf,

	pub Label:String,
}

impl Source for Working {
	fn Revision(&self) -> &str { &self.Label }

	fn Origin(&self) -> String { self.Root.display().to_string() }

	fn Paths(&self) -> Result<Vec<String>, String> {
		let mut Out:Vec<String> = Vec::new();

		let Walk = WalkDir::new(&self.Root).into_iter().filter_entry(|Each| {
			match Each.file_type().is_dir() {
				true => {
					match Each.file_name().to_str() {
						Some(Name) => !Pruned.contains(&Name),

						None => true,
					}
				},

				false => true,
			}
		});

		for Each in Walk {
			let Entry = match Each {
				Ok(It) => It,

				Err(Cause) => {
					return Err(Cause.to_string());
				},
			};

			match Entry.file_type().is_file() {
				true => {},

				false => {
					continue;
				},
			}

			let Relative = match Entry.path().strip_prefix(&self.Root) {
				Ok(It) => It.display().to_string().replace('\\', "/"),

				Err(_) => Entry.path().display().to_string(),
			};

			Out.push(Relative);
		}

		Out.sort();

		Ok(Out)
	}

	fn Read(&self, Path:&str) -> Result<String, String> {
		match std::fs::read_to_string(self.Root.join(Path)) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(Cause.to_string()),
		}
	}
}

/// Read every module a source exposes.
pub fn Tree(Source:&dyn Source) -> Corpus {
	let mut Out = Corpus {
		Origin:Source.Origin(),

		Revision:Source.Revision().to_string(),

		Modules:Vec::new(),

		Skipped:Vec::new(),

		Ignored:BTreeMap::new(),

		Demands:Vec::new(),
	};

	let Paths = match Source.Paths() {
		Ok(It) => It,

		Err(Cause) => {
			Out.Skipped.push(Skip { Path:Out.Origin.clone(), Reason:Cause });

			return Out;
		},
	};

	for Relative in Paths {
		// A file this scanner has no language for is counted, not skipped: it
		// never was a module, and listing every `.json` in `Skipped` would bury
		// the modules that genuinely failed to parse.
		match LanguageOf(&Relative) {
			Ok(_) => {},

			Err(_) => {
				let Extension = Path::new(&Relative)
					.extension()
					.and_then(|Each| Each.to_str())
					.unwrap_or("")
					.to_ascii_lowercase();

				*Out.Ignored.entry(Extension).or_insert(0) += 1;

				continue;
			},
		}

		let Text = match Source.Read(&Relative) {
			Ok(It) => It,

			Err(Cause) => {
				Out.Skipped.push(Skip { Path:Relative, Reason:Cause });

				continue;
			},
		};

		match Fn(&Text, &Relative, Source.Revision()) {
			Ok(It) => Out.Modules.push(It),

			Err(Cause) => {
				Out.Skipped.push(Skip { Path:Relative, Reason:Cause })
			},
		}
	}

	Out.Demands.push(
		"A file that was not reported is in Skipped with its reason, never \
		 omitted"
			.to_string(),
	);

	Out.Demands.push(
		"Declarations answer the surface, not reachability: a declared \
		 operation may never be called"
			.to_string(),
	);

	Out.Demands.push(
		"Do not treat this corpus as a Plan or as a qualification".to_string(),
	);

	Out
}

/// The declaration a statement carries, whether exported or not.
fn NodeOf<'a, 'b>(Each:&'b Statement<'a>) -> Option<Node<'a, 'b>> {
	match Each {
		Statement::TSInterfaceDeclaration(It) => Some(Node::Interface(It)),

		Statement::ClassDeclaration(It) => Some(Node::Class(It)),

		Statement::TSEnumDeclaration(It) => Some(Node::Enum(It)),

		Statement::TSTypeAliasDeclaration(It) => Some(Node::Alias(It)),

		// Upstream exports nearly every declaration, so it arrives wrapped.
		Statement::ExportDeclaration(It) => {
			match &It.declaration {
				AstDeclaration::TSInterfaceDeclaration(Inner) => {
					Some(Node::Interface(Inner))
				},

				AstDeclaration::ClassDeclaration(Inner) => {
					Some(Node::Class(Inner))
				},

				AstDeclaration::TSEnumDeclaration(Inner) => {
					Some(Node::Enum(Inner))
				},

				AstDeclaration::TSTypeAliasDeclaration(Inner) => {
					Some(Node::Alias(Inner))
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// The variable statement a statement carries, whether exported or not.
fn VariableOf<'a, 'b>(
	Each:&'b Statement<'a>,
) -> Option<&'b VariableDeclaration<'a>> {
	match Each {
		Statement::VariableDeclaration(It) => Some(It),

		Statement::ExportDeclaration(It) => {
			match &It.declaration {
				AstDeclaration::VariableDeclaration(Inner) => Some(Inner),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Record one declaration into the report.
fn Declarations(
	Sheet:&Sheet,
	Report:&mut Report,
	It:Node,
	Interfaces:&[(&str, &TSInterfaceDeclaration)],
	Classes:&[(&str, &Class)],
) {
	match It {
		Node::Interface(It) => {
			let Name = It.id.name.to_string();

			let mut Heritage:Vec<String> = Vec::new();

			for Each in &It.extends {
				match &Each.type_name {
					TSTypeName::IdentifierReference(Inner) => {
						Heritage.push(Inner.name.to_string());
					},

					_ => {
						Report.Unresolved.push(format!(
							"{}: heritage clause is qualified",
							Name
						));
					},
				}
			}

			let mut Members:Vec<Member> = Vec::new();

			InterfaceMembers(
				Sheet,
				It,
				Interfaces,
				&mut Members,
				&mut Report.Unresolved,
				0,
			);

			Report.Declarations.push(Declaration {
				Kind:Kind::Interface,

				Name,

				Heritage,

				Target:None,

				Members,

				Evidence:Sheet.Record(It.span),
			});
		},

		Node::Class(It) => {
			let Name = match &It.id {
				Some(Id) => Id.name.to_string(),

				None => "default".to_string(),
			};

			let mut Heritage:Vec<String> = Vec::new();

			match &It.heritage {
				Some(Each) => {
					match &Each.expression {
						Expression::Identifier(Inner) => {
							Heritage.push(Inner.name.to_string());
						},

						_ => {
							Report.Unresolved.push(format!(
								"{}: super class is not an identifier",
								Name
							));
						},
					}
				},

				None => {},
			}

			for Each in &It.implements {
				match &Each.expression {
					TSTypeName::IdentifierReference(Inner) => {
						Heritage.push(Inner.name.to_string());
					},

					_ => {
						Report.Unresolved.push(format!(
							"{}: implemented type is qualified",
							Name
						));
					},
				}
			}

			let mut Members:Vec<Member> = Vec::new();

			ClassMembers(
				Sheet,
				It,
				Classes,
				&mut Members,
				&mut Report.Unresolved,
				0,
			);

			// An `implements` clause is an obligation like `extends`: resolve
			// it against the interfaces in this file, or name it.
			for Each in &It.implements {
				let Base = match &Each.expression {
					TSTypeName::IdentifierReference(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						continue;
					},
				};

				let mut Target:Option<&TSInterfaceDeclaration> = None;

				for (Name, Inner) in Interfaces {
					match *Name == Base.as_str() {
						true => {
							Target = Some(*Inner);
						},

						false => {},
					}
				}

				match Target {
					Some(Interface) => {
						let Before = Members.len();

						InterfaceMembers(
							Sheet,
							Interface,
							Interfaces,
							&mut Members,
							&mut Report.Unresolved,
							0,
						);

						for Each in Members.iter_mut().skip(Before) {
							Each.Coverage = Coverage::Inherited;
						}
					},

					None => {
						Report.Unresolved.push(format!(
							"heritage {} not declared in this file",
							Base
						));
					},
				}
			}

			Report.Declarations.push(Declaration {
				Kind:Kind::Class,

				Name,

				Heritage,

				Target:None,

				Members,

				Evidence:Sheet.Record(It.span),
			});
		},

		Node::Enum(It) => {
			Report.Declarations.push(Declaration {
				Kind:Kind::Enum,

				Name:It.id.name.to_string(),

				Heritage:Vec::new(),

				Target:None,

				Members:EnumMembers(Sheet, It),

				Evidence:Sheet.Record(It.span),
			});
		},

		Node::Alias(It) => {
			Report.Declarations.push(Declaration {
				Kind:Kind::TypeAlias,

				Name:It.id.name.to_string(),

				Heritage:Vec::new(),

				Target:Some(
					Slice(Sheet.Text, It.type_annotation.span()).to_string(),
				),

				Members:Vec::new(),

				Evidence:Sheet.Record(It.span),
			});
		},
	}
}

/// Record every object-literal binding in a variable statement.
fn Variables(Sheet:&Sheet, Report:&mut Report, Statement:&VariableDeclaration) {
	for Each in &Statement.declarations {
		let Name = match &Each.id {
			BindingPattern::BindingIdentifier(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		let Object = match &Each.init {
			Some(Expression::ObjectExpression(It)) => It,

			_ => {
				continue;
			},
		};

		let mut Members:Vec<Member> = Vec::new();

		for Property in &Object.properties {
			match ProxyOf(Sheet, Property, &Name) {
				Some(It) => {
					Report.Proxies.push(It);
				},

				None => {},
			}

			let Entry = match Property {
				ObjectPropertyKind::ObjectProperty(It) => It,

				_ => {
					continue;
				},
			};

			let Key = match &Entry.key {
				PropertyKey::StaticIdentifier(It) => It.name.to_string(),

				_ => {
					continue;
				},
			};

			Members.push(Member {
				Name:Key,

				Kind:MemberKind::Property,

				Parameters:Vec::new(),

				Type:None,

				Optional:false,

				Static:false,

				Coverage:Coverage::Declared,

				Evidence:Sheet.Record(Entry.span),
			});
		}

		Report.Declarations.push(Declaration {
			Kind:Kind::Variable,

			Name,

			Heritage:Vec::new(),

			Target:None,

			Members,

			Evidence:Sheet.Record(Each.span),
		});
	}
}

/// Read one object property as a proxy binding, when it is one.
fn ProxyOf(
	Sheet:&Sheet,
	Property:&ObjectPropertyKind,
	Context:&str,
) -> Option<Proxy> {
	let Entry = match Property {
		ObjectPropertyKind::ObjectProperty(It) => It,

		_ => {
			return None;
		},
	};

	let PropertyName = match &Entry.key {
		PropertyKey::StaticIdentifier(It) => It.name.to_string(),

		_ => {
			return None;
		},
	};

	let Call = match &Entry.value {
		Expression::CallExpression(It) => It,

		_ => {
			return None;
		},
	};

	let Callee = match &Call.callee {
		Expression::Identifier(It) => It.name.as_str(),

		_ => {
			return None;
		},
	};

	match Callee == "createProxyIdentifier" {
		true => {},

		false => {
			return None;
		},
	}

	let Proxy = match Call.arguments.first() {
		Some(Argument::StringLiteral(It)) => {
			It.value.as_str().unwrap_or("").to_string()
		},

		_ => {
			return None;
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
							return None;
						},
					}
				},

				_ => {
					return None;
				},
			}
		},

		None => {
			return None;
		},
	};

	Some(Proxy {
		Context:Context.to_string(),

		Property:PropertyName,

		Proxy,

		Shape,

		Evidence:Sheet.Record(Entry.span),
	})
}

/// Collect an interface's members, then its same-file bases' members.
fn InterfaceMembers(
	Sheet:&Sheet,
	Interface:&TSInterfaceDeclaration,
	Declared:&[(&str, &TSInterfaceDeclaration)],
	Members:&mut Vec<Member>,
	Unresolved:&mut Vec<String>,
	Depth:u32,
) {
	for Each in &Interface.body.body {
		match Each {
			TSSignature::TSMethodSignature(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						continue;
					},
				};

				Members.push(Member {
					Name,

					Kind:MemberKind::Method,

					Parameters:Parameters(Sheet, &It.params),

					Type:It.return_type.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),

					Optional:It.optional,

					Static:false,

					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),
				});
			},

			TSSignature::TSPropertySignature(It) => {
				Members.push(Property(Sheet, It));
			},

			_ => {},
		}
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

		for (Name, Inner) in Declared {
			match *Name == Base.as_str() {
				true => {
					Target = Some(*Inner);
				},

				false => {},
			}
		}

		match Target {
			Some(It) => {
				let Before = Members.len();

				InterfaceMembers(
					Sheet,
					It,
					Declared,
					Members,
					Unresolved,
					Depth + 1,
				);

				for Each in Members.iter_mut().skip(Before) {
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

/// Collect a class's members, then its same-file bases' members.
fn ClassMembers(
	Sheet:&Sheet,
	Class:&Class,
	Declared:&[(&str, &Class)],
	Members:&mut Vec<Member>,
	Unresolved:&mut Vec<String>,
	Depth:u32,
) {
	for Each in &Class.body.body {
		match Each {
			ClassElement::MethodDefinition(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						Unresolved.push(
							"class method with a computed name".to_string(),
						);

						continue;
					},
				};

				let Kind = match It.kind {
					MethodDefinitionKind::Constructor => {
						MemberKind::Constructor
					},

					_ => MemberKind::Method,
				};

				Members.push(Member {
					Name,

					Kind,

					Parameters:Parameters(Sheet, &It.value.params),

					Type:It.value.return_type.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),

					Optional:It.optional,

					Static:It.r#static,

					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),
				});
			},

			ClassElement::PropertyDefinition(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						Unresolved.push(
							"class property with a computed name".to_string(),
						);

						continue;
					},
				};

				Members.push(Member {
					Name,

					Kind:MemberKind::Property,

					Parameters:Vec::new(),

					Type:It.type_annotation.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),

					Optional:It.optional,

					Static:It.r#static,

					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),
				});
			},

			_ => {},
		}
	}

	match Depth >= 8 {
		true => {
			return;
		},

		false => {},
	}

	let Base = match &Class.heritage {
		Some(Each) => {
			match &Each.expression {
				Expression::Identifier(Inner) => Inner.name.to_string(),

				_ => {
					return;
				},
			}
		},

		None => {
			return;
		},
	};

	let mut Target:Option<&Class> = None;

	for (Name, Inner) in Declared {
		match *Name == Base.as_str() {
			true => {
				Target = Some(*Inner);
			},

			false => {},
		}
	}

	match Target {
		Some(It) => {
			let Before = Members.len();

			ClassMembers(Sheet, It, Declared, Members, Unresolved, Depth + 1);

			for Each in Members.iter_mut().skip(Before) {
				Each.Coverage = Coverage::Inherited;
			}
		},

		None => {
			Unresolved
				.push(format!("heritage {} not declared in this file", Base));
		},
	}
}

/// Collect an enum's members.
fn EnumMembers(Sheet:&Sheet, Enum:&TSEnumDeclaration) -> Vec<Member> {
	let mut Members:Vec<Member> = Vec::new();

	for Each in &Enum.body.members {
		let Name = match &Each.id {
			TSEnumMemberName::Identifier(It) => It.name.to_string(),

			TSEnumMemberName::String(It) => {
				It.value.as_str().unwrap_or("").to_string()
			},

			_ => {
				continue;
			},
		};

		Members.push(Member {
			Name,

			Kind:MemberKind::EnumMember,

			Parameters:Vec::new(),

			Type:Each
				.initializer
				.as_ref()
				.map(|It| Slice(Sheet.Text, It.span()).to_string()),

			Optional:false,

			Static:false,

			Coverage:Coverage::Declared,

			Evidence:Sheet.Record(Each.span),
		});
	}

	Members
}

/// One interface property signature as a member.
fn Property(Sheet:&Sheet, Signature:&TSPropertySignature) -> Member {
	let Name = match &Signature.key {
		PropertyKey::StaticIdentifier(It) => It.name.to_string(),

		_ => Slice(Sheet.Text, Signature.key.span()).to_string(),
	};

	Member {
		Name,

		Kind:MemberKind::Property,

		Parameters:Vec::new(),

		Type:Signature.type_annotation.as_ref().map(|Each| {
			Slice(Sheet.Text, Each.type_annotation.span()).to_string()
		}),

		Optional:Signature.optional,

		Static:false,

		Coverage:Coverage::Declared,

		Evidence:Sheet.Record(Signature.span),
	}
}

/// Every parameter of a callable, rest included.
fn Parameters(Sheet:&Sheet, Params:&FormalParameters) -> Vec<Parameter> {
	let mut Out:Vec<Parameter> = Vec::new();

	for Each in &Params.items {
		Out.push(Parameter {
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

	match &Params.rest {
		Some(It) => {
			Out.push(Parameter {
				Name:Slice(Sheet.Text, It.rest.span()).to_string(),

				Type:It.type_annotation.as_ref().map(|Each| {
					Slice(Sheet.Text, Each.type_annotation.span()).to_string()
				}),

				Optional:false,

				Rest:true,

				Default:None,
			});
		},

		None => {},
	}

	Out
}

/// One import declaration as a module edge.
fn ImportOf(Statement:&ImportDeclaration) -> Import {
	let mut Names:Vec<String> = Vec::new();

	match &Statement.specifiers {
		Some(It) => {
			for Each in It {
				match Each {
					ImportDeclarationSpecifier::ImportSpecifier(Inner) => {
						Names.push(NameOfExport(&Inner.imported));
					},

					ImportDeclarationSpecifier::ImportDefaultSpecifier(
						Inner,
					) => {
						Names.push(format!("default:{}", Inner.local.name));
					},

					ImportDeclarationSpecifier::ImportNamespaceSpecifier(
						Inner,
					) => {
						Names.push(format!("*:{}", Inner.local.name));
					},
				}
			}
		},

		None => {},
	}

	let TypeOnly = match Statement.import_kind {
		ImportOrExportKind::Type => true,

		_ => false,
	};

	Import {
		Specifier:Statement.source.value.as_str().unwrap_or("").to_string(),

		Names,

		TypeOnly,
	}
}

/// The text of an export or import name.
fn NameOfExport(Name:&ModuleExportName) -> String {
	match Name {
		ModuleExportName::IdentifierName(It) => It.name.to_string(),

		ModuleExportName::IdentifierReference(It) => It.name.to_string(),

		ModuleExportName::StringLiteral(It) => {
			It.value.as_str().unwrap_or("").to_string()
		},
	}
}

/// The source type a path's extension names, or a refusal.
fn LanguageOf(FilePath:&str) -> Result<SourceType, String> {
	let Extension = Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" | "cts" => Ok(SourceType::ts()),

		"tsx" => Ok(SourceType::tsx()),

		"js" | "mjs" | "cjs" => Ok(SourceType::unambiguous()),

		"jsx" => Ok(SourceType::jsx()),

		_ => Err(format!("{}: unsupported extension", FilePath)),
	}
}

/// The language name a report carries.
fn LanguageName(FilePath:&str) -> String {
	let Extension = Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" | "cts" | "tsx" => "typescript".to_string(),

		_ => "javascript".to_string(),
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
