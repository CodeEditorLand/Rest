//! # Fact::Upstream::Contribution::Symbols: imported constant and settings-key resolution
//!
//! ## Contract
//!
//! - `Scan(Files, Known) -> (Index, Vec<Parsed_File>)`: parses each TypeScript
//!   source module once through the shared OXC boundary (`Parse::File`/AST
//!   traversal), builds its local string constants, string enums, namespaces,
//!   object-literal string maps, import bindings and export bindings, and
//!   collects the AST-derived source rows (import specifiers, context keys,
//!   view/container ids, configuration `properties` objects/references).
//! - `Build(Files, Known) -> Index`: the same symbol index without the source
//!   rows.
//! - `Resolve_Expression(Index, Module, Expr) -> Option<String>`: resolves one
//!   expression through local declarations, relative imports, re-exports,
//!   `export *`, aliases and member access.
//! - `Resolve_Object_Entries(Index, Module, Expr) ->
//!   Option<Vec<Resolved_Entry>>`: resolves an object literal declaration
//!   (local or imported) into its property entries, including computed keys and
//!   spreads.
//! - `Resolve_Configurations(Index, Module, Parsed) -> Vec<Resolved_Entry>`:
//!   resolves the AST-collected `properties` object/reference occurrences into
//!   entries, inlining spread objects from the same or imported modules.
//! - Refuses malformed or unterminated source with empty results (a file with
//!   OXC parse diagnostics contributes no module or source rows); an unresolved
//!   computed key is a hole, never guessed.
//!
//! ## Limits
//!
//! - Not a full TypeScript evaluator: template interpolation, bracket indexing,
//!   class static members and arbitrary runtime expressions are not evaluated.
//! - Relative imports only; package imports and path aliases are unresolved.
//! - Top-level `const` string/alias/object declarations, enums, namespaces and
//!   object-literal maps contribute; computed keys resolve identifier/member
//!   paths, not calls or template expressions.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// One resolved configuration property entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved_Entry {
	pub Key: String,

	pub Type: String,

	pub Symbol: String,

	pub Index: usize,
}

#[derive(Clone, Debug, Default)]
struct Module {
	Values: BBTreeMap<String, String>,

	Containers: BBTreeMap<String, BBTreeMap<String, String>>,

	Aliases: BBTreeMap<String, Path_Ref>,

	Imports: BBTreeMap<String, Import_Binding>,

	Exported_Local: BBTreeMap<String, String>,

	ReExports: BBTreeMap<String, (String, String)>,

	Star: Vec<String>,

	Objects: BBTreeMap<String, Vec<Object_Entry>>,
}

#[derive(Clone, Debug)]
struct Import_Binding {
	Target: String,

	Imported: Option<String>,

	Namespace: bool,
}

#[derive(Clone, Debug)]
struct Path_Ref {
	Base: String,

	Segments: Vec<String>,
}

#[derive(Clone, Debug)]
enum Object_Key {
	Literal(String),

	Computed { Symbol: String, Target: Path_Ref },

	Computed_Literal { Symbol: String, Value: String },

	Spread { Symbol: String, Target: Path_Ref },
}

#[derive(Clone, Debug)]
struct Object_Entry {
	Key: Object_Key,

	Value_String: Option<String>,

	Type: String,

	Index: usize,
}

#[derive(Clone, Debug)]
enum Id_Value {
	Literal(String),

	Identifier(String),
}

/// The symbol index over every candidate source module.
#[derive(Clone, Debug, Default)]
pub struct Index {
	Modules: BBTreeMap<String, Module>,
}

/// AST-derived source rows collected alongside one module's symbol index.
#[derive(Clone, Debug, Default)]
pub(super) struct Parsed_File {
	pub(super) Specifiers: Vec<String>,

	pub(super) Contexts: Vec<(String, usize)>,

	pub(super) Views: BBTreeMap<String, usize>,

	pub(super) Containers: BBTreeMap<String, usize>,

	Properties: Vec<Vec<Object_Entry>>,

	References: Vec<(Path_Ref, usize)>,

	pub(super) Proposals: Vec<(String, String)>,

	pub(super) Diagnostics: Vec<String>,
}

fn Slice(Text: &str, Start: u32, End: u32) -> Option<String> {
	Text.get(Start as usize..End as usize)
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
}

fn Literal_String(Expr: &Expression) -> Option<String> {
	match Expr {
		Expression::StringLiteral(Lit) => Lit.value.as_str().map(str::to_string),

		Expression::TSAsExpression(As) => Literal_String(&As.expression),

		Expression::TSSatisfiesExpression(Satisfies) => {
			Literal_String(&Satisfies.expression)
		},

		Expression::TSNonNullExpression(NonNull) => {
			Literal_String(&NonNull.expression)
		},

		_ => None,
	}
}

fn Path_From_Member(Member: &StaticMemberExpression) -> Option<Path_Ref> {
	let mut Path = Path_From_Expression(&Member.object)?;

	Path
		.Segments
		.push(Member.property.name.as_str().to_string());

	Some(Path)
}

fn Path_From_Expression(Expr: &Expression) -> Option<Path_Ref> {
	match Expr {
		Expression::Identifier(Ident) => Some(Path_Ref {
			Base: Ident.name.as_str().to_string(),

			Segments: Vec::new(),
		}),

		Expression::StaticMemberExpression(Member) => Path_From_Member(Member),

		Expression::TSNonNullExpression(NonNull) => {
			Path_From_Expression(&NonNull.expression)
		},

		Expression::TSAsExpression(As) => Path_From_Expression(&As.expression),

		Expression::TSSatisfiesExpression(Satisfies) => {
			Path_From_Expression(&Satisfies.expression)
		},

		Expression::ParenthesizedExpression(Paren) => {
			Path_From_Expression(&Paren.expression)
		},

		_ => None,
	}
}

fn Path_From_Key(Key: &PropertyKey) -> Option<Path_Ref> {
	match Key {
		PropertyKey::Identifier(Ident) => Some(Path_Ref {
			Base: Ident.name.as_str().to_string(),

			Segments: Vec::new(),
		}),

		PropertyKey::StaticMemberExpression(Member) => Path_From_Member(Member),

		PropertyKey::TSNonNullExpression(NonNull) => {
			Path_From_Expression(&NonNull.expression)
		},

		PropertyKey::TSAsExpression(As) => Path_From_Expression(&As.expression),

		PropertyKey::TSSatisfiesExpression(Satisfies) => {
			Path_From_Expression(&Satisfies.expression)
		},

		PropertyKey::ParenthesizedExpression(Paren) => {
			Path_From_Expression(&Paren.expression)
		},

		_ => None,
	}
}

fn Path_From_Text(Expr: &str) -> Option<Path_Ref> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Expression::Fn(
		&Allocator,
		Expr,
		Syntactic::TypeScript::Oxc::SourceType::ts(),
	)
	.ok()?;

	if Literal_String(&Parsed).is_some() {
		return None;
	}

	Path_From_Expression(&Parsed)
}

fn Value_Type(Expr: &Expression) -> String {
	let Expression::ObjectExpression(Object) = Expr else {
		return String::new();
	};

	for Kind in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Property) = Kind else {
			continue;
		};

		let Is_Type = match &Property.key {
			PropertyKey::StaticIdentifier(Key) => Key.name.as_str() == "type",

			PropertyKey::StaticStringLiteral(Key) => {
				Key.value.as_str() == Some("type")
			},

			_ => false,
		};

		if !Is_Type {
			continue;
		}

		if let Some(Value) = Literal_String(&Property.value) {
			return Value;
		}

		if let Expression::ArrayExpression(Array) = &Property.value {
			if let Some(ArrayExpressionElement::StringLiteral(Lit)) =
				Array.elements.first()
			{
				if let Some(Value) = Lit.value.as_str() {
					return Value.to_string();
				}
			}
		}

		break;
	}

	String::new()
}

fn Entries_From_Object(Object: &ObjectExpression, Text: &str) -> Vec<Object_Entry> {
	let mut Out: Vec<Object_Entry> = Vec::new();

	for Kind in &Object.properties {
		match Kind {
			ObjectPropertyKind::ObjectProperty(Property) => {
				if Property.shorthand {
					continue;
				}

				let Key = match &Property.key {
					PropertyKey::StaticIdentifier(Key) => {
						Object_Key::Literal(Key.name.as_str().to_string())
					},

					PropertyKey::StaticStringLiteral(Key) => {
						let Some(Value) = Key.value.as_str() else {
							continue;
						};

						Object_Key::Literal(Value.to_string())
					},

					PropertyKey::StringLiteral(Lit) => {
						let Some(Value) = Lit.value.as_str() else {
							continue;
						};

						let Span = Property.key.span();

						let Some(Symbol) = Slice(Text, Span.start, Span.end) else {
							continue;
						};

						Object_Key::Computed_Literal {
							Symbol,

							Value: Value.to_string(),
						}
					},

					_ => {
						let Span = Property.key.span();

						let Some(Symbol) = Slice(Text, Span.start, Span.end) else {
							continue;
						};

						let Some(Target) = Path_From_Key(&Property.key) else {
							continue;
						};

						Object_Key::Computed { Symbol, Target }
					},
				};

				Out.push(Object_Entry {
					Key,

					Value_String: Literal_String(&Property.value),

					Type: Value_Type(&Property.value),

					Index: Property.span.start as usize,
				});
			},

			ObjectPropertyKind::SpreadProperty(Spread) => {
				let Some(Target) = Path_From_Expression(&Spread.argument) else {
					continue;
				};

				let Some(Symbol) =
					Slice(Text, Spread.argument.span().start, Spread.argument.span().end)
				else {
					continue;
				};

				Out.push(Object_Entry {
					Key: Object_Key::Spread { Symbol, Target },

					Value_String: None,

					Type: String::new(),

					Index: Spread.span.start as usize,
				});
			},

			ObjectPropertyKind::MethodProperty(_) => {},
		}
	}

	Out
}

fn Id_Value_From_Expression(Expr: &Expression) -> Option<Id_Value> {
	if let Some(Value) = Literal_String(Expr) {
		return Some(Id_Value::Literal(Value));
	}

	if let Expression::Identifier(Ident) = Expr {
		return Some(Id_Value::Identifier(Ident.name.as_str().to_string()));
	}

	None
}

fn Object_Id_Value(Object: &ObjectExpression) -> Option<Id_Value> {
	for Kind in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Property) = Kind else {
			continue;
		};

		let Is_Id = match &Property.key {
			PropertyKey::StaticIdentifier(Key) => Key.name.as_str() == "id",

			PropertyKey::StaticStringLiteral(Key) => {
				Key.value.as_str() == Some("id")
			},

			_ => false,
		};

		if Is_Id {
			return Id_Value_From_Expression(&Property.value);
		}
	}

	None
}

fn Export_Name(Name: &ModuleExportName) -> Option<String> {
	match Name {
		ModuleExportName::IdentifierName(Each) => {
			Some(Each.name.as_str().to_string())
		},

		ModuleExportName::IdentifierReference(Each) => {
			Some(Each.name.as_str().to_string())
		},

		_ => None,
	}
}

fn Resolve_Id(
	Consts: &BBTreeMap<String, String>,

	ID: Id_Value,
) -> Option<String> {
	match ID {
		Id_Value::Literal(Value) => Some(Value),

		Id_Value::Identifier(Name) => Consts.get(&Name).cloned(),
	}
}

fn Insert_Field(Module: &mut Module, Name: &str, Key: &str, Value: String) {
	Module.Values.insert(format!("{Name}.{Key}"), Value.clone());

	Module
		.Containers
		.entry(Name.to_string())
		.or_default()
		.insert(Key.to_string(), Value);
}

fn Handle_Import(
	Module: &mut Module,

	It: &ImportDeclaration,

	Relative: &str,

	Known: &BBTreeMap<String, usize>,
) {
	let Some(Source) = It.source.value.as_str() else {
		return;
	};

	let Some(Target) = super::Source::Resolve(Relative, Source, Known) else {
		return;
	};

	let Some(Specifiers) = &It.specifiers else {
		return;
	};

	for Specifier in Specifiers {
		match Specifier {
			ImportDeclarationSpecifier::ImportSpecifier(Specifier) => {
				if Specifier.import_kind == ImportOrExportKind::Type {
					continue;
				}

				let Some(Imported) = Export_Name(&Specifier.imported) else {
					continue;
				};

				Module.Imports.insert(
					Specifier.local.name.as_str().to_string(),
					Import_Binding {
						Target: Target.clone(),

						Imported: Some(Imported),

						Namespace: false,
					},
				);
			},

			ImportDeclarationSpecifier::ImportDefaultSpecifier(Specifier) => {
				Module.Imports.insert(
					Specifier.local.name.as_str().to_string(),
					Import_Binding {
						Target: Target.clone(),

						Imported: Some(String::from("default")),

						Namespace: false,
					},
				);
			},

			ImportDeclarationSpecifier::ImportNamespaceSpecifier(Specifier) => {
				Module.Imports.insert(
					Specifier.local.name.as_str().to_string(),
					Import_Binding {
						Target: Target.clone(),

						Imported: None,

						Namespace: true,
					},
				);
			},
		}
	}
}

fn Handle_Export_From(
	Module: &mut Module,

	It: &ExportFromDeclaration,

	Relative: &str,

	Known: &BBTreeMap<String, usize>,
) {
	if It.export_kind == ImportOrExportKind::Type {
		return;
	}

	let Some(Source) = It.source.value.as_str() else {
		return;
	};

	let Some(Target) = super::Source::Resolve(Relative, Source, Known) else {
		return;
	};

	for Specifier in &It.specifiers {
		if Specifier.export_kind == ImportOrExportKind::Type {
			continue;
		}

		let (Some(Imported), Some(Exported)) = (
			Export_Name(&Specifier.local),
			Export_Name(&Specifier.exported),
		) else {
			continue;
		};

		Module
			.ReExports
			.insert(Exported, (Target.clone(), Imported));
	}
}

fn Handle_Export_All(
	Module: &mut Module,

	It: &ExportAllDeclaration,

	Relative: &str,

	Known: &BBTreeMap<String, usize>,
) {
	if It.export_kind == ImportOrExportKind::Type || It.exported.is_some() {
		return;
	}

	let Some(Source) = It.source.value.as_str() else {
		return;
	};

	let Some(Target) = super::Source::Resolve(Relative, Source, Known) else {
		return;
	};

	if !Module.Star.contains(&Target) {
		Module.Star.push(Target);
	}
}

fn Handle_Named_Export(Module: &mut Module, It: &ExportNamedDeclaration) {
	if It.export_kind == ImportOrExportKind::Type {
		return;
	}

	for Specifier in &It.specifiers {
		if Specifier.export_kind == ImportOrExportKind::Type {
			continue;
		}

		let (Some(Local), Some(Exported)) = (
			Export_Name(&Specifier.local),
			Export_Name(&Specifier.exported),
		) else {
			continue;
		};

		Module.Exported_Local.insert(Exported, Local);
	}
}

fn Handle_Const_Declaration(
	Module: &mut Module,

	Decl: &VariableDeclaration,

	Text: &str,

	Exported: bool,
) {
	if Decl.kind != VariableDeclarationKind::Const {
		return;
	}

	for Declarator in &Decl.declarations {
		let BindingPattern::BindingIdentifier(Ident) = &Declarator.id else {
			continue;
		};

		let Name = Ident.name.as_str().to_string();

		let Some(Init) = &Declarator.init else {
			continue;
		};

		let mut Recognized = false;

		if let Some(Value) = Literal_String(Init) {
			Module.Values.insert(Name.clone(), Value);

			Recognized = true;
		} else if let Expression::ObjectExpression(Object) = Init {
			let Entries = Entries_From_Object(Object, Text);

			for Entry in &Entries {
				if let (Object_Key::Literal(Key), Some(Value)) =
					(&Entry.Key, &Entry.Value_String)
				{
					Insert_Field(Module, &Name, Key, Value.clone());
				}
			}

			Module.Objects.insert(Name.clone(), Entries);

			Recognized = true;
		} else if let Some(Path) = Path_From_Expression(Init) {
			Module.Aliases.insert(Name.clone(), Path);

			Recognized = true;
		}

		if Exported && Recognized {
			Module.Exported_Local.insert(Name.clone(), Name);
		}
	}
}

fn Handle_Enum(Module: &mut Module, Enum: &TSEnumDeclaration, Exported: bool) {
	let Name = Enum.id.name.as_str().to_string();

	for Member in &Enum.body.members {
		let TSEnumMemberName::Identifier(Ident) = &Member.id else {
			continue;
		};

		let Some(Expression::StringLiteral(Lit)) = &Member.initializer else {
			continue;
		};

		let Some(Value) = Lit.value.as_str() else {
			continue;
		};

		Insert_Field(Module, &Name, Ident.name.as_str(), Value.to_string());
	}

	if Exported {
		Module.Exported_Local.insert(Name.clone(), Name);
	}
}

fn Handle_Namespace(
	Module: &mut Module,

	Namespace: &TSNamespaceDeclaration,

	Exported: bool,
) {
	if Namespace.kind != TSNamespaceDeclarationKind::Namespace {
		return;
	}

	let TSNamespaceDeclarationBody::TSModuleBlock(Block) = &Namespace.body else {
		return;
	};

	let Name = Namespace.id.name.as_str().to_string();

	for Statement in &Block.body {
		let Variable = match Statement {
			Statement::VariableDeclaration(Decl) => Some(&**Decl),

			Statement::ExportDeclaration(Export) => match &Export.declaration {
				Declaration::VariableDeclaration(Decl) => Some(&**Decl),

				_ => None,
			},

			_ => None,
		};

		let Some(Variable) = Variable else {
			continue;
		};

		if Variable.kind != VariableDeclarationKind::Const {
			continue;
		}

		for Declarator in &Variable.declarations {
			let BindingPattern::BindingIdentifier(Ident) = &Declarator.id else {
				continue;
			};

			let Some(Init) = &Declarator.init else {
				continue;
			};

			let Some(Value) = Literal_String(Init) else {
				continue;
			};

			Insert_Field(Module, &Name, Ident.name.as_str(), Value);
		}
	}

	if Exported {
		Module.Exported_Local.insert(Name.clone(), Name);
	}
}

fn Module_From_Program(
	Program: &Program,

	Relative: &str,

	Text: &str,

	Known: &BBTreeMap<String, usize>,
) -> Module {
	let mut Module = Module::default();

	for Statement in &Program.body {
		match Statement {
			Statement::ImportDeclaration(It) => {
				Handle_Import(&mut Module, It, Relative, Known);
			},

			Statement::ExportFromDeclaration(It) => {
				Handle_Export_From(&mut Module, It, Relative, Known);
			},

			Statement::ExportAllDeclaration(It) => {
				Handle_Export_All(&mut Module, It, Relative, Known);
			},

			Statement::ExportNamedDeclaration(It) => {
				Handle_Named_Export(&mut Module, It);
			},

			Statement::ExportDeclaration(Export) => match &Export.declaration {
				Declaration::VariableDeclaration(Decl) => {
					Handle_Const_Declaration(&mut Module, Decl, Text, true);
				},

				Declaration::TSEnumDeclaration(Enum) => {
					Handle_Enum(&mut Module, Enum, true);
				},

				Declaration::TSNamespaceDeclaration(Namespace) => {
					Handle_Namespace(&mut Module, Namespace, true);
				},

				_ => {},
			},

			Statement::VariableDeclaration(Decl) => {
				Handle_Const_Declaration(&mut Module, Decl, Text, false);
			},

			Statement::TSEnumDeclaration(Enum) => {
				Handle_Enum(&mut Module, Enum, false);
			},

			Statement::TSNamespaceDeclaration(Namespace) => {
				Handle_Namespace(&mut Module, Namespace, false);
			},

			_ => {},
		}
	}

	Module
}

struct File_Collector<'a> {
	Text: &'a str,

	Qualified: bool,

	Specifiers: Vec<String>,

	Contexts: Vec<(String, usize)>,

	Const_Strings: BBTreeMap<String, String>,

	Raw_Views: Vec<(Id_Value, usize)>,

	Raw_Containers: Vec<(Id_Value, usize)>,

	Object_Properties: Vec<Vec<Object_Entry>>,

	References: Vec<(Path_Ref, usize)>,

	Proposals: Vec<(String, String)>,
}

impl<'a> File_Collector<'a> {
	fn New(Relative: &str, Text: &'a str) -> Self {
		Self {
			Text,

			Qualified: Relative.ends_with("ConfigurationSchema.ts"),

			Specifiers: Vec::new(),

			Contexts: Vec::new(),

			Const_Strings: BBTreeMap::new(),

			Raw_Views: Vec::new(),

			Raw_Containers: Vec::new(),

			Object_Properties: Vec::new(),

			References: Vec::new(),

			Proposals: Vec::new(),
		}
	}

	fn Finish(self) -> Parsed_File {
		let File_Collector {
			Text: _,

			Qualified,
			Specifiers,
			Contexts,
			Const_Strings,
			Raw_Views,
			Raw_Containers,
			Object_Properties,
			References,
			Proposals,
		} = self;

		let mut Views: BBTreeMap<String, usize> = BBTreeMap::new();

		for (ID, Start) in Raw_Views {
			if let Some(ID) = Resolve_Id(&Const_Strings, ID) {
				Views.entry(ID).or_insert(Start);
			}
		}

		let mut Containers: BBTreeMap<String, usize> = BBTreeMap::new();

		for (ID, Start) in Raw_Containers {
			if let Some(ID) = Resolve_Id(&Const_Strings, ID) {
				Containers.entry(ID).or_insert(Start);
			}
		}

		let (Properties, References) = if Qualified {
			(Object_Properties, References)
		} else {
			(Vec::new(), Vec::new())
		};

		Parsed_File {
			Specifiers,
			Contexts,
			Views,
			Containers,
			Properties,
			References,
			Proposals,
			Diagnostics: Vec::new(),
		}
	}
}

fn Type_Name_Matches(Name: &TSTypeName, Expected: &str) -> bool {
	match Name {
		TSTypeName::IdentifierReference(Ident) => Ident.name.as_str() == Expected,

		TSTypeName::QualifiedName(Qualified) => {
			Type_Name_Matches(&Qualified.left, Expected)
				|| Qualified.right.name.as_str() == Expected
		},

		_ => false,
	}
}

impl<'a> Visit<'a> for File_Collector<'_> {
	fn visit_import_declaration(&mut self, It: &ImportDeclaration<'a>) {
		if let Some(Source) = It.source.value.as_str() {
			self.Specifiers.push(Source.to_string());
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_from_declaration(
		&mut self,

		It: &ExportFromDeclaration<'a>,
	) {
		if let Some(Source) = It.source.value.as_str() {
			self.Specifiers.push(Source.to_string());
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It: &ExportAllDeclaration<'a>) {
		if let Some(Source) = It.source.value.as_str() {
			self.Specifiers.push(Source.to_string());
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_import_expression(&mut self, It: &ImportExpression<'a>) {
		if let Expression::StringLiteral(Lit) = &It.source {
			if let Some(Source) = Lit.value.as_str() {
				self.Specifiers.push(Source.to_string());
			}
		}

		walk::walk_import_expression(self, It);
	}

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		let Callee = match &It.callee {
			Expression::Identifier(Ident) => {
				Some((Ident.name.as_str(), Ident.span.start as usize))
			},

			Expression::StaticMemberExpression(Member) => Some((
				Member.property.name.as_str(),
				Member.property.span.start as usize,
			)),

			_ => None,
		};

		if let Some((Name, Start)) = Callee {
			match Name {
				"registerConfiguration" => self.Qualified = true,

				"registerViewContainer" => {
					if let Some(Argument::ObjectExpression(Object)) =
						It.arguments.first()
					{
						if let Some(ID) = Object_Id_Value(Object) {
							self.Raw_Containers.push((ID, Start));
						}
					}
				},

				"registerViews" => {
					if let Some(Argument::ArrayExpression(Array)) =
						It.arguments.first()
					{
						for Element in &Array.elements {
							let ArrayExpressionElement::ObjectExpression(Object) =
								Element
							else {
								continue;
							};

							if let Some(ID) = Object_Id_Value(Object) {
								self.Raw_Views.push((ID, Start));
							}
						}
					}
				},

				_ => {},
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_new_expression(&mut self, It: &NewExpression<'a>) {
		if let Expression::Identifier(Ident) = &It.callee {
			if Ident.name.as_str() == "RawContextKey" {
				if let Some(Argument::StringLiteral(Lit)) =
					It.arguments.first()
				{
					if let Some(Key) = Lit.value.as_str() {
						self
							.Contexts
							.push((Key.to_string(), It.span.start as usize));
					}
				}
			}
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_variable_declaration(&mut self, It: &VariableDeclaration<'a>) {
		if It.kind == VariableDeclarationKind::Const {
			for Declarator in &It.declarations {
				if let BindingPattern::BindingIdentifier(Ident) = &Declarator.id {
					if let Some(Init) = &Declarator.init {
						if let Some(Value) = Literal_String(Init) {
							self.Const_Strings
								.insert(Ident.name.as_str().to_string(), Value);
						}
					}
				}
			}
		}

		walk::walk_variable_declaration(self, It);
	}

	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		if !It.shorthand {
			let Key_Name = match &It.key {
				PropertyKey::StaticIdentifier(Key) => Some(Key.name.as_str()),

				PropertyKey::StaticStringLiteral(Key) => Key.value.as_str(),

				_ => None,
			};

			if Key_Name == Some("properties") {
				match &It.value {
					Expression::ObjectExpression(Object) => {
						self.Object_Properties
							.push(Entries_From_Object(Object, self.Text));
					},

					Other => {
						if let Some(Path) = Path_From_Expression(Other) {
							self.References
								.push((Path, It.span.start as usize));
						}
					},
				}
			}
		}

		if let PropertyKey::StaticIdentifier(Key) = &It.key {
			if let Expression::ObjectExpression(Object) = &It.value {
				for Kind in &Object.properties {
					if let ObjectPropertyKind::ObjectProperty(Property) = Kind {
						if let (
							PropertyKey::StaticIdentifier(Name),
							Expression::StringLiteral(Lit),
						) = (&Property.key, &Property.value)
						{
							if Name.name.as_str() == "proposal" {
								if let Some(Value) = Lit.value.as_str() {
									self.Proposals.push((
										Key.name.as_str().to_string(),
										Value.to_string(),
									));
								}

								break;
							}
						}
					}
				}
			}
		}

		walk::walk_object_property(self, It);
	}

	fn visit_identifier_reference(&mut self, It: &IdentifierReference<'a>) {
		if It.name.as_str() == "IConfigurationNode" {
			self.Qualified = true;
		}

		walk::walk_identifier_reference(self, It);
	}

	fn visit_ts_type_reference(&mut self, It: &TSTypeReference<'a>) {
		if Type_Name_Matches(&It.type_name, "IConfigurationNode") {
			self.Qualified = true;
		}

		walk::walk_ts_type_reference(self, It);
	}
}

fn Parse_File(
	Relative: &str,

	Text: &str,

	Known: &BBTreeMap<String, usize>,
) -> (Module, Parsed_File) {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Relative);

	if !Parsed.diagnostics.is_empty() {
		let Diagnostics = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return (
			Module::default(),
			Parsed_File { Diagnostics, ..Parsed_File::default() },
		);
	}

	let Module = Module_From_Program(&Parsed.program, Relative, Text, Known);

	let mut Collector = File_Collector::New(Relative, Text);

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	(Module, Collector.Finish())
}

/// Parse all candidate files once and return the symbol index plus per-file rows.
pub(super) fn Scan(
	Files: &[(String, String)],

	Known: &BBTreeMap<String, usize>,
) -> (Index, Vec<Parsed_File>) {
	let Parsed: Vec<(Module, Parsed_File)> =
		super::Parallel_Map(Files, |(Relative, Text)| {
			Parse_File(Relative, Text, Known)
		});

	let mut Out: Index = Index::default();

	let mut Rows: Vec<Parsed_File> = Vec::with_capacity(Files.len());

	for ((Relative, _), (Module, Parsed)) in Files.iter().zip(Parsed) {
		Out.Modules.insert(Relative.clone(), Module);

		Rows.push(Parsed);
	}

	(Out, Rows)
}

/// Build the symbol index over all candidate source files.
pub fn Build(
	Files: &[(String, String)],

	Known: &BBTreeMap<String, usize>,
) -> Index {
	Scan(Files, Known).0
}

fn Resolve_Local(
	Module: &Module,

	Base: &str,

	Segments: &[String],
) -> Option<String> {
	if Segments.is_empty() {
		return Module.Values.get(Base).cloned();
	}

	let mut Path = Base.to_string();

	for (Index, Segment) in Segments.iter().enumerate() {
		let Map = Module.Containers.get(&Path)?;

		let Value = Map.get(Segment)?;

		if Index + 1 == Segments.len() {
			return Some(Value.clone());
		}

		Path = format!("{Path}.{Segment}");
	}

	None
}

fn Resolve_Local_Binding(
	Index: &Index,

	Module_Key: &str,

	Module: &Module,

	Local: &str,

	Segments: &[String],

	Visited: &mut BBTreeSet<String>,
) -> Option<String> {
	if let Some(Value) = Resolve_Local(Module, Local, Segments) {
		return Some(Value);
	}

	if let Some(Alias) = Module.Aliases.get(Local) {
		if Segments.is_empty() {
			let Guard = format!("{Module_Key}#alias:{Local}");

			if !Visited.insert(Guard.clone()) {
				return None;
			}

			let Out = Resolve_Path_Visited(Index, Module_Key, Alias, Visited);

			Visited.remove(&Guard);

			return Out;
		}
	}

	if Module.Imports.contains_key(Local) {
		let Binding = Module.Imports.get(Local)?.clone();

		if Binding.Namespace {
			let (First, Rest) = Segments.split_first()?;

			return Resolve_Export_Visited(
				Index,
				&Binding.Target,
				First,
				Rest,
				Visited,
			);
		}

		return Resolve_Export_Visited(
			Index,
			&Binding.Target,
			Binding.Imported.as_deref().unwrap_or("default"),
			Segments,
			Visited,
		);
	}

	None
}

fn Resolve_Export_Visited(
	Index: &Index,

	Module_Key: &str,

	Name: &str,

	Segments: &[String],

	Visited: &mut BBTreeSet<String>,
) -> Option<String> {
	let Guard = format!("{Module_Key}#export:{Name}");

	if !Visited.insert(Guard.clone()) {
		return None;
	}

	let Out = (|| {
		let Module = Index.Modules.get(Module_Key)?;

		if let Some(Local) = Module.Exported_Local.get(Name) {
			if let Some(Value) = Resolve_Local_Binding(
				Index, Module_Key, Module, Local, Segments, Visited,
			) {
				return Some(Value);
			}
		}

		if let Some((Target, Imported)) = Module.ReExports.get(Name) {
			if let Some(Value) = Resolve_Export_Visited(
				Index, Target, Imported, Segments, Visited,
			) {
				return Some(Value);
			}
		}

		for Target in &Module.Star {
			if let Some(Value) =
				Resolve_Export_Visited(Index, Target, Name, Segments, Visited)
			{
				return Some(Value);
			}
		}

		None
	})();

	Visited.remove(&Guard);

	Out
}

fn Resolve_Path_Visited(
	Index: &Index,

	Module_Key: &str,

	Path: &Path_Ref,

	Visited: &mut BBTreeSet<String>,
) -> Option<String> {
	let Module = Index.Modules.get(Module_Key)?;

	if let Some(Alias) = Module.Aliases.get(&Path.Base) {
		if Path.Segments.is_empty() {
			let Guard = format!("{Module_Key}#alias:{}", Path.Base);

			if !Visited.insert(Guard.clone()) {
				return None;
			}

			let Out = Resolve_Path_Visited(Index, Module_Key, Alias, Visited);

			Visited.remove(&Guard);

			return Out;
		}
	}

	Resolve_Local_Binding(
		Index,
		Module_Key,
		Module,
		&Path.Base,
		&Path.Segments,
		Visited,
	)
}

/// Resolve one expression in `Module`.
pub fn Resolve_Expression(
	Index: &Index,

	Module: &str,

	Expr: &str,
) -> Option<String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Expression::Fn(
		&Allocator,
		Expr,
		Syntactic::TypeScript::Oxc::SourceType::ts(),
	)
	.ok()?;

	if let Some(Value) = Literal_String(&Parsed) {
		return Some(Value);
	}

	let Path = Path_From_Expression(&Parsed)?;

	Resolve_Path_Visited(Index, Module, &Path, &mut BBTreeSet::new())
}

fn Resolve_Object_Target(
	Index: &Index,

	Module_Key: &str,

	Path: &Path_Ref,

	Visited: &mut BBTreeSet<String>,
) -> Option<(String, String)> {
	let Module = Index.Modules.get(Module_Key)?;

	if Path.Segments.is_empty() && Module.Objects.contains_key(&Path.Base) {
		return Some((Module_Key.to_string(), Path.Base.clone()));
	}

	if Path.Segments.is_empty() {
		if let Some(Local) = Module.Exported_Local.get(&Path.Base) {
			if Module.Objects.contains_key(Local) {
				return Some((Module_Key.to_string(), Local.clone()));
			}
		}
	}

	if let Some(Binding) = Module.Imports.get(&Path.Base) {
		if Binding.Namespace {
			let (First, Rest) = Path.Segments.split_first()?;

			if !Rest.is_empty() {
				return None;
			}

			return Resolve_Exported_Object(
				Index,
				&Binding.Target,
				First,
				Visited,
			);
		}

		if !Path.Segments.is_empty() {
			return None;
		}

		return Resolve_Exported_Object(
			Index,
			&Binding.Target,
			Binding.Imported.as_deref().unwrap_or("default"),
			Visited,
		);
	}

	None
}

fn Resolve_Exported_Object(
	Index: &Index,

	Module_Key: &str,

	Name: &str,

	Visited: &mut BBTreeSet<String>,
) -> Option<(String, String)> {
	let Guard = format!("{Module_Key}#object:{Name}");

	if !Visited.insert(Guard.clone()) {
		return None;
	}

	let Out = (|| {
		let Module = Index.Modules.get(Module_Key)?;

		if let Some(Local) = Module.Exported_Local.get(Name) {
			if Module.Objects.contains_key(Local) {
				return Some((Module_Key.to_string(), Local.clone()));
			}

			if Module.Imports.contains_key(Local) {
				let Binding = Module.Imports.get(Local)?.clone();

				if Binding.Namespace {
					return None;
				}

				return Resolve_Exported_Object(
					Index,
					&Binding.Target,
					Binding.Imported.as_deref().unwrap_or("default"),
					Visited,
				);
			}
		}

		if let Some((Target, Imported)) = Module.ReExports.get(Name) {
			if let Some(Found) =
				Resolve_Exported_Object(Index, Target, Imported, Visited)
			{
				return Some(Found);
			}
		}

		for Target in &Module.Star {
			if let Some(Found) =
				Resolve_Exported_Object(Index, Target, Name, Visited)
			{
				return Some(Found);
			}
		}

		None
	})();

	Visited.remove(&Guard);

	Out
}

fn Resolve_Object_Entries_At(
	Index: &Index,

	Module_Key: &str,

	Entries: &[Object_Entry],

	Visited: &mut BBTreeSet<String>,
) -> Vec<Resolved_Entry> {
	let mut Out: Vec<Resolved_Entry> = Vec::new();

	for Entry in Entries {
		match &Entry.Key {
			Object_Key::Literal(Key) => {
				Out.push(Resolved_Entry {
					Key: Key.clone(),

					Type: Entry.Type.clone(),

					Symbol: String::new(),

					Index: Entry.Index,
				});
			},

			Object_Key::Computed { Symbol, Target } => {
				if let Some(Key) =
					Resolve_Path_Visited(Index, Module_Key, Target, Visited)
				{
					Out.push(Resolved_Entry {
						Key,

						Type: Entry.Type.clone(),

						Symbol: Symbol.clone(),

						Index: Entry.Index,
					});
				}
			},

			Object_Key::Computed_Literal { Symbol, Value } => {
				Out.push(Resolved_Entry {
					Key: Value.clone(),

					Type: Entry.Type.clone(),

					Symbol: Symbol.clone(),

					Index: Entry.Index,
				});
			},

			Object_Key::Spread { Symbol, Target } => {
				if let Some((Target_Module, Target_Object)) =
					Resolve_Object_Target(Index, Module_Key, Target, Visited)
				{
					if let Some(Target_Data) = Index.Modules.get(&Target_Module) {
						if let Some(Inner) = Target_Data.Objects.get(&Target_Object)
						{
							let Guard = format!(
								"{Target_Module}#object-entry:{Target_Object}"
							);

							if Visited.insert(Guard.clone()) {
								let Nested = Resolve_Object_Entries_At(
									Index,
									&Target_Module,
									Inner,
									Visited,
								);

								Visited.remove(&Guard);

								for mut Each in Nested {
									Each.Index = Entry.Index;

									if Each.Symbol.is_empty() {
										Each.Symbol = format!("{Symbol}.{}", Each.Key);
									}

									Out.push(Each);
								}
							}
						}
					}
				}
			},
		}
	}

	Out
}

/// Resolve an object literal declaration (local or imported) into its entries.
pub fn Resolve_Object_Entries(
	Index: &Index,

	Module: &str,

	Expr: &str,
) -> Option<Vec<Resolved_Entry>> {
	let Path = Path_From_Text(Expr)?;

	let (Target_Module, Target_Object) =
		Resolve_Object_Target(Index, Module, &Path, &mut BBTreeSet::new())?;

	let Target = Index.Modules.get(&Target_Module)?;

	let Entries = Target.Objects.get(&Target_Object)?;

	Some(Resolve_Object_Entries_At(
		Index,
		&Target_Module,
		Entries,
		&mut BBTreeSet::new(),
	))
}

/// Resolve the AST-collected `properties` objects and references for one file.
pub(super) fn Resolve_Configurations(
	Index: &Index,

	Module: &str,

	Parsed: &Parsed_File,
) -> Vec<Resolved_Entry> {
	let mut Out: Vec<Resolved_Entry> = Vec::new();

	for Entries in &Parsed.Properties {
		Out.extend(Resolve_Object_Entries_At(
			Index,
			Module,
			Entries,
			&mut BBTreeSet::new(),
		));
	}

	for (Path, Index_At) in &Parsed.References {
		let Some((Target_Module, Target_Object)) =
			Resolve_Object_Target(Index, Module, Path, &mut BBTreeSet::new())
		else {
			continue;
		};

		let Some(Target) = Index.Modules.get(&Target_Module) else {
			continue;
		};

		let Some(Entries) = Target.Objects.get(&Target_Object) else {
			continue;
		};

		let mut Resolved = Resolve_Object_Entries_At(
			Index,
			&Target_Module,
			Entries,
			&mut BBTreeSet::new(),
		);

		for Each in &mut Resolved {
			Each.Index = *Index_At;
		}

		Out.extend(Resolved);
	}

	Out
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Files(
		Entries: &[(&str, &str)],
	) -> (Vec<(String, String)>, BBTreeMap<String, usize>) {
		let Files: Vec<(String, String)> = Entries
			.iter()
			.map(|(Path, Text)| ((*Path).to_string(), (*Text).to_string()))
			.collect();

		let Known: BBTreeMap<String, usize> = Files
			.iter()
			.enumerate()
			.map(|(Index, (Path, _))| (Path.clone(), Index))
			.collect();

		(Files, Known)
	}

	#[test]
	fn resolves_imported_constants_reexports_enums_objects_and_spreads() {
		let (Files, Known) = Files(&[
			(
				"vs/platform/chat/common/chatSettings.ts",
				"export const ChatAIDisabledSettingId = 'chat.disableAIFeatures';\n",
			),
			(
				"vs/workbench/contrib/chat/common/constants.ts",
				"export { ChatAIDisabledSettingId } from '../../../../platform/chat/common/chatSettings.js';\nexport const enum ChatConfiguration {\n\tSimple = 'chat.simple',\n}\n",
			),
			(
				"vs/platform/other/constants.ts",
				"export const OtherSetting = 'other.setting';\nexport const map = { alpha: 'map.alpha', beta: 'map.beta' };\n",
			),
			(
				"vs/workbench/contrib/chat/browser/chat.shared.contribution.ts",
				"import { ChatAIDisabledSettingId, ChatConfiguration } from '../common/constants.js';\nimport { OtherSetting as Renamed, map } from '../../../../platform/other/constants.js';\nconst props = {\n\t[ChatAIDisabledSettingId]: { type: 'boolean' },\n\t[ChatConfiguration.Simple]: { type: 'string' },\n\t[Renamed]: { type: 'string' },\n\t[map.alpha]: { type: 'string' },\n};\nregisterConfiguration({ properties: { ...props } });\n",
			),
		]);

		let Index = Build(&Files, &Known);

		let Module =
			"vs/workbench/contrib/chat/browser/chat.shared.contribution.ts";

		assert_eq!(
			Resolve_Expression(&Index, Module, "ChatAIDisabledSettingId"),
			Some(String::from("chat.disableAIFeatures"))
		);

		assert_eq!(
			Resolve_Expression(&Index, Module, "ChatConfiguration.Simple"),
			Some(String::from("chat.simple"))
		);

		assert_eq!(
			Resolve_Expression(&Index, Module, "Renamed"),
			Some(String::from("other.setting"))
		);

		assert_eq!(
			Resolve_Expression(&Index, Module, "map.alpha"),
			Some(String::from("map.alpha"))
		);

		let Entries = Resolve_Object_Entries(&Index, Module, "props")
			.expect("props entries");

		let Keys: Vec<&str> =
			Entries.iter().map(|Each| Each.Key.as_str()).collect();

		assert_eq!(
			Keys,
			vec![
				"chat.disableAIFeatures",
				"chat.simple",
				"other.setting",
				"map.alpha"
			]
		);

		let Chat = Entries
			.iter()
			.find(|Each| Each.Key == "chat.disableAIFeatures")
			.expect("chat row");

		assert_eq!(Chat.Symbol, "ChatAIDisabledSettingId");
	}

	#[test]
	fn unresolved_computed_keys_are_skipped() {
		let (Files, Known) = Files(&[(
			"vs/workbench/contrib/x/browser/x.ts",
			"registerConfiguration({ properties: { [MissingSymbol]: { type: 'string' } } });\n",
		)]);

		let (Index, Parsed) = Scan(&Files, &Known);

		let Module = "vs/workbench/contrib/x/browser/x.ts";

		let Entries = Resolve_Configurations(&Index, Module, &Parsed[0]);

		assert!(Entries.is_empty(), "unresolved key must not be guessed");
	}
}

use Syntactic::TypeScript::{
	Oxc::{
		Ast::ast::{
			Argument,
			ArrayExpressionElement,
			BindingPattern,
			CallExpression,
			Declaration,
			ExportAllDeclaration,
			ExportFromDeclaration,
			ExportNamedDeclaration,
			Expression,
			IdentifierReference,
			ImportDeclaration,
			ImportDeclarationSpecifier,
			ImportExpression,
			ImportOrExportKind,
			ModuleExportName,
			NewExpression,
			ObjectExpression,
			ObjectProperty,
			ObjectPropertyKind,
			Program,
			PropertyKey,
			Statement,
			StaticMemberExpression,
			TSEnumDeclaration,
			TSEnumMemberName,
			TSNamespaceDeclaration,
			TSNamespaceDeclarationBody,
			TSNamespaceDeclarationKind,
			TSTypeName,
			TSTypeReference,
			VariableDeclaration,
			VariableDeclarationKind,
		},
		GetSpan,
	},
	Traverse::{Visit, walk},
};
