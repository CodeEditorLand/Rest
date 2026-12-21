//! # Fact::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row>, String>`: parses
//!   every domain module under Mountain's `Track/Effect/CreateEffectForRequest`
//!   with `syn`, extracts the method strings its `Matches` function accepts and
//!   the literal arms its `CreateEffect` match dispatches, and resolves each
//!   exact string against the wire vocabulary owned by `Common::IPC::Channel`.
//! - `Row`: `{ Domain, Method, Kind, Known }` where `Kind` is `Exact` (match
//!   arm or `==`), `Prefix` (`starts_with`), `Suffix` (`ends_with`) or `Gate`
//!   (a domain whose predicate carries no literal, e.g. the shim). `Known` is
//!   true when an `Exact` method matches a channel wire after normalising
//!   dots/colons and case (`Authentication.GetSession` is compared as
//!   `authentication:getsession`).
//! - `CreateEffect` match arms are the claim source for a domain whose
//!   `Matches` carries no literal (the generated `Claims` shape), so such a
//!   domain can switch to `Claims` without circularity; a domain whose
//!   `Matches` has a literal keeps that predicate as its authority.
//! - A domain whose `Matches` delegates to `crate::EffectClaims::Matches` or
//!   `Claims` keeps its reflected kind (`Exact`/`Prefix`/`Suffix`/`Gate`) from
//!   the committed generated `Rows` table (`Generated/EffectClaims.rs` beside
//!   the domains' `Source` ancestor), so switching a prefix domain does not
//!   lose its prefix claim on the next fact scan.
//! - `Write(<dir>, <rows>) -> Result<usize, String>`: writes
//!   `<dir>/effectClaims.json`.
//! - `MUST` derive every claim from the parsed module AST (`syn::File`), never
//!   by byte or line scanning (mechanism: `syn` items, `ExprMatch` arms, `Pat`
//!   literals); no wire name is listed here.
//! - Refuses an unreadable domain directory, an unparseable module or channel
//!   file with `Err` (mechanism: `Result`); a module without a `Matches`
//!   function is skipped, never guessed.
//!
//! ## Limits
//!
//! - `CreateEffect` arm scanning reads only literal patterns at the outer
//!   `match MethodName`; a guard or binding arm is not a claim.
//! - Vocabulary resolution is a normalised comparison (case, `.` and `:` folded
//!   to `:`); a domain alias whose prefix differs (`Authentication` vs `auth`)
//!   still reports `Known == false`.
//!
//! Because: the claim table was hand-listed in every domain's `Matches` and
//! duplicated the IPC vocabulary; reflecting it makes the build the single
//! author of the routing facts.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use syn::{Expr, File, Item, Lit, Pat, Stmt, parse::Parser as _};

/// One claimed method, with its domain and how the domain matches it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The domain module name (e.g. `Clipboard`).
	pub Domain:String,

	/// The method or prefix the domain claims.
	pub Method:String,

	/// `Exact`, `Prefix`, `Suffix` or `Gate`.
	pub Kind:String,

	/// Whether an `Exact` method resolves to a wire in `Common::IPC::Channel`.
	pub Known:bool,
}

/// Reflect every domain's `Matches` predicate and `CreateEffect` arms into
/// claim rows.
///
/// # Errors
///
/// Returns a message when the domain directory or channel file cannot be
/// read, or when a module or the channel file does not parse.
pub fn Fn(Domains:&Path, Channel:&Path) -> Result<Vec<Row>, String> {
	let Wires:BTreeSet<String> =
		Wires_Of(Channel)?.into_iter().map(|Each| Normalise(&Each)).collect();

	let Generated = Generated_Rows(Domains);

	let Entries = std::fs::read_dir(Domains).map_err(|Cause| {
		format!("effect claims {}: {Cause}", Domains.display())
	})?;

	let mut Files:Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry.map_err(|Cause| {
			format!("effect claims {}: {Cause}", Domains.display())
		})?;

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Path.file_stem().and_then(|Each| Each.to_str()) == Some("Utilities")
		{
			continue;
		}

		Files.push(Path);
	}

	Files.sort();

	let mut Out:Vec<Row> = Vec::new();

	for File in Files {
		let Some(Domain) =
			File.file_stem().and_then(|Each| Each.to_str()).map(str::to_owned)
		else {
			continue;
		};

		let Text = std::fs::read_to_string(&File).map_err(|Cause| {
			format!("effect claims {}: {Cause}", File.display())
		})?;

		let Source = syn::parse_file(&Text)
			.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

		let Some(Matches) = Function(&Source, "Matches") else {
			continue;
		};

		let mut Claims:Vec<(String, &'static str)> =
			match Delegates(&Matches.block) {
				true => Generated.get(&Domain).cloned().unwrap_or_default(),

				false => Forms(&Matches.block.stmts),
			};

		if Claims.is_empty() {
			if let Some(Effect) = Function(&Source, "CreateEffect") {
				for Arm in Arms(&Effect.block.stmts) {
					Claims.push((Arm, "Exact"));
				}
			}
		}

		if Claims.is_empty() {
			Out.push(Row {
				Domain,

				Method:String::from("*"),

				Kind:String::from("Gate"),

				Known:false,
			});

			continue;
		}

		for (Method, Kind) in Claims {
			let Known =
				Kind == "Exact" && Resolves(&Wires, &Normalise(&Method));

			Out.push(Row {
				Domain:Domain.clone(),

				Method,

				Kind:String::from(Kind),

				Known,
			});
		}
	}

	Ok(Out)
}

/// Write the reflected rows to `<Dir>/effectClaims.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Write(Dir:&Path, Rows:&[Row]) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	std::fs::write(
		Dir.join("effectClaims.json"),
		serde_json::to_string_pretty(Rows)
			.map_err(|Cause| format!("fact tree effectClaims: {Cause}"))?,
	)
	.map_err(|Cause| format!("fact tree write effectClaims: {Cause}"))?;

	Ok(Rows.len())
}

/// Domain-prefix → wire-prefix aliases: upstream declares the dotted claim
/// spelling, not the channel wire prefix, so the few prefixes that differ are
/// named here and used only for `Known` resolution.
const Alias:&[(&str, &str)] = &[
	("authentication:", "auth:"),
	("command:", "commands:"),
	("filesystem:", "file:"),
	("task:", "tasks:"),
	("workspace:", "workspaces:"),
];

/// Whether a normalised exact claim names a channel wire, directly or through
/// the authored domain-prefix alias map.
fn Resolves(Wires:&BTreeSet<String>, Claim:&str) -> bool {
	if Wires.contains(Claim) {
		return true;
	}

	for (From, To) in Alias {
		if let Some(Rest) = Claim.strip_prefix(From) {
			if Wires.contains(&format!("{To}{Rest}")) {
				return true;
			}
		}
	}

	false
}

/// Fold a claim or wire into one comparison spelling: lowercase, with `.`
/// and `:` both treated as the wire separator.
fn Normalise(Wire:&str) -> String {
	Wire.chars()
		.map(|Each| {
			match Each {
				'.' | ':' => ':',

				Other => Other.to_ascii_lowercase(),
			}
		})
		.collect()
}

/// One `Variant => "wire"` row of the `DefineChannels!` table.
struct WireRow {
	/// The wire string literal.
	Wire:syn::LitStr,
}

impl syn::parse::Parse for WireRow {
	/// Parse `Variant => "wire"`.
	fn parse(Input:syn::parse::ParseStream) -> syn::Result<Self> {
		let _Variant:syn::Ident = Input.parse()?;

		Input.parse::<syn::Token![=>]>()?;

		let Wire:syn::LitStr = Input.parse()?;

		Ok(WireRow { Wire })
	}
}

/// The wire strings declared in `Common::IPC::Channel`'s `DefineChannels!`
/// `Variant => "wire"` table.
fn Wires_Of(Channel:&Path) -> Result<BTreeSet<String>, String> {
	let Text = std::fs::read_to_string(Channel).map_err(|Cause| {
		format!("effect claims {}: {Cause}", Channel.display())
	})?;

	let Source = syn::parse_file(&Text)
		.map_err(|Cause| format!("{}: {Cause}", Channel.display()))?;

	let mut Wires:BTreeSet<String> = BTreeSet::new();

	for Item in &Source.items {
		let Item::Macro(Each) = Item else {
			continue;
		};

		if !Each.mac.path.is_ident("DefineChannels") {
			continue;
		}

		let Rows = syn::punctuated::Punctuated::<WireRow, syn::Token![,]>::parse_terminated
			.parse2(Each.mac.tokens.clone())
			.map_err(|Cause| {
				format!("{}: DefineChannels!: {Cause}", Channel.display())
			})?;

		for Row in Rows {
			Wires.insert(Row.Wire.value());
		}
	}

	Ok(Wires)
}

/// The `(domain -> [(method, kind)])` rows of the committed generated module
/// beside the domains' `Source` ancestor, when it exists.
fn Generated_Rows(
	Domains:&Path,
) -> BTreeMap<String, Vec<(String, &'static str)>> {
	let mut Out:BTreeMap<String, Vec<(String, &'static str)>> = BTreeMap::new();

	let Some(Source) =
		Domains.parent().and_then(Path::parent).and_then(Path::parent)
	else {
		return Out;
	};

	let Ok(Text) =
		std::fs::read_to_string(Source.join("Generated/EffectClaims.rs"))
	else {
		return Out;
	};

	let Ok(Parsed) = syn::parse_file(&Text) else {
		return Out;
	};

	for Item in &Parsed.items {
		let Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != "Rows" {
			continue;
		}

		let Some(Array) = Array_Of(&Constant.expr) else {
			continue;
		};

		for Element in &Array.elems {
			let Expr::Tuple(Tuple) = Element else {
				continue;
			};

			let Parts:Vec<String> =
				Tuple.elems.iter().filter_map(Literal).collect();

			if Parts.len() != 3 {
				continue;
			}

			let Kind:&'static str = match Parts[2].as_str() {
				"Exact" => "Exact",

				"Prefix" => "Prefix",

				"Suffix" => "Suffix",

				"Gate" => "Gate",

				_ => continue,
			};

			Out.entry(Parts[0].clone())
				.or_insert_with(Vec::new)
				.push((Parts[1].clone(), Kind));
		}
	}

	Out
}

/// The array behind an `&[...]` or `[...]` expression.
fn Array_Of(Expression:&Expr) -> Option<&syn::ExprArray> {
	match Expression {
		Expr::Reference(Each) => Array_Of(&Each.expr),

		Expr::Array(Each) => Some(Each),

		_ => None,
	}
}

/// Whether a block calls into the generated `EffectClaims` module.
fn Delegates(Block:&syn::Block) -> bool {
	struct Seek {
		/// True once a path naming `EffectClaims` is seen.
		Found:bool,
	}

	impl<'ast> syn::visit::Visit<'ast> for Seek {
		/// Mark a path that names the generated module.
		fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
			if Node
				.path
				.segments
				.iter()
				.any(|Each| Each.ident == "EffectClaims")
			{
				self.Found = true;
			}

			syn::visit::visit_expr_path(self, Node);
		}
	}

	let mut Visitor = Seek { Found:false };

	syn::visit::Visit::visit_block(&mut Visitor, Block);

	Visitor.Found
}

/// One named function in a file.
fn Function<'a>(Source:&'a File, Name:&str) -> Option<&'a syn::ItemFn> {
	for Each in &Source.items {
		if let Item::Fn(Value) = Each {
			if Value.sig.ident == Name {
				return Some(Value);
			}
		}
	}

	None
}

/// The outer `match MethodName` of one block.
fn Find<'a>(Statements:&'a [Stmt]) -> Option<&'a syn::ExprMatch> {
	for Each in Statements {
		if let Stmt::Expr(Expr::Match(Value), _) = Each {
			if IsMethod(&Value.expr, "MethodName") {
				return Some(Value);
			}
		}
	}

	None
}

/// The `(method, kind)` pairs one `Matches` body claims, in source order.
fn Forms(Statements:&[Stmt]) -> Vec<(String, &'static str)> {
	match Find(Statements) {
		Some(Value) => {
			let mut Out:Vec<(String, &'static str)> = Vec::new();

			for Arm in &Value.arms {
				let Expr::Lit(Literal) = &*Arm.body else {
					continue;
				};

				let Lit::Bool(Bool) = &Literal.lit else {
					continue;
				};

				if !Bool.value {
					continue;
				}

				for Text in Patterns(&Arm.pat) {
					if !Out.iter().any(|(Each, _)| *Each == Text) {
						Out.push((Text, "Exact"));
					}
				}
			}

			Out
		},

		None => {
			match Statements.last() {
				Some(Stmt::Expr(Value, _)) => ExprForms(Value),

				_ => Vec::new(),
			}
		},
	}
}

/// The predicate forms one expression states, when the predicate is not a
/// match.
fn ExprForms(Expression:&Expr) -> Vec<(String, &'static str)> {
	match Expression {
		Expr::Paren(Each) => ExprForms(&Each.expr),

		Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::Or(_) | syn::BinOp::And(_) => {
					let mut Forms = ExprForms(&Each.left);

					Forms.extend(ExprForms(&Each.right));

					Forms
				},

				syn::BinOp::Eq(_) => {
					match (
						IsMethod(&Each.left, "MethodName"),
						Literal(&Each.right),
					) {
						(true, Some(Text)) => vec![(Text, "Exact")],

						_ => {
							match (
								IsMethod(&Each.right, "MethodName"),
								Literal(&Each.left),
							) {
								(true, Some(Text)) => {
									vec![(Text, "Exact")]
								},

								_ => Vec::new(),
							}
						},
					}
				},

				_ => Vec::new(),
			}
		},

		Expr::MethodCall(Each) => {
			match (Each.method.to_string().as_str(), Each.args.first()) {
				("starts_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => vec![(Text, "Prefix")],

						None => Vec::new(),
					}
				},

				("ends_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => vec![(Text, "Suffix")],

						None => Vec::new(),
					}
				},

				_ => Vec::new(),
			}
		},

		Expr::Match(Value) => {
			let mut Out:Vec<(String, &'static str)> = Vec::new();

			for Arm in &Value.arms {
				let Expr::Lit(Literal) = &*Arm.body else {
					continue;
				};

				let Lit::Bool(Bool) = &Literal.lit else {
					continue;
				};

				if !Bool.value {
					continue;
				}

				for Text in Patterns(&Arm.pat) {
					if !Out.iter().any(|(Each, _)| *Each == Text) {
						Out.push((Text, "Exact"));
					}
				}
			}

			Out
		},

		_ => Vec::new(),
	}
}

/// The operation literals one `CreateEffect` body implements.
fn Arms(Statements:&[Stmt]) -> Vec<String> {
	let Some(Value) = Find(Statements) else {
		return Vec::new();
	};

	let mut Operations:Vec<String> = Vec::new();

	for Arm in &Value.arms {
		for Text in Patterns(&Arm.pat) {
			if !Operations.contains(&Text) {
				Operations.push(Text);
			}
		}
	}

	Operations
}

/// The string literals one pattern names.
fn Patterns(Pattern:&Pat) -> Vec<String> {
	match Pattern {
		Pat::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => vec![Value.value()],

				_ => Vec::new(),
			}
		},

		Pat::Or(Each) => Each.cases.iter().flat_map(Patterns).collect(),

		Pat::Paren(Each) => Patterns(&Each.pat),

		_ => Vec::new(),
	}
}

/// Whether an expression is the named binding.
fn IsMethod(Expression:&Expr, Name:&str) -> bool {
	match Expression {
		Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident == Name,

				None => false,
			}
		},

		_ => false,
	}
}

/// The string literal an expression is, when it is one.
fn Literal(Expression:&Expr) -> Option<String> {
	match Expression {
		Expr::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => Some(Value.value()),

				_ => None,
			}
		},

		_ => None,
	}
}
