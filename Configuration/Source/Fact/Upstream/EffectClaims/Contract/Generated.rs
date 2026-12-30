//! # Fact::Upstream::EffectClaims::Generated: the committed generated rows table
//!
//! ## Contract
//!
//! - `Fn(<Domains>) -> BBTreeMap<String, Vec<(String, &'static str)>>`: reads
//!   the `Rows` table of `Generated/Rest/EffectClaims.rs` under the domains'
//!   `Configuration` ancestor and returns `domain -> [(method, kind)]`. It
//!   accepts both a literal tuple-array `Rows` const and the compact
//!   `STRINGS` + `ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` columns decoded by
//!   `Build_Rows`.
//! - Refuses a missing or unparseable generated module by returning an empty
//!   map (mechanism: `let ... else` early returns), and skips a row whose tuple
//!   is not three literals or whose kind is not one of the four spellings
//!   (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Reads only the `Rows` const of the generated module; a differently named
//!   table is ignored.
//! - The generated module is optional: an absent one yields no rows.

/// The `(domain -> [(method, kind)])` rows of the committed generated module
/// under the domains' `Configuration` ancestor, when it exists.
pub fn Fn(Domains:&Path) -> BBTreeMap<String, Vec<(String, &'static str)>> {
	let mut Out:BBTreeMap<String, Vec<(String, &'static str)>> =
		BBTreeMap::new();

	let Some(Configuration) = Domains
		.parent()
		.and_then(Path::parent)
		.and_then(Path::parent)
		.and_then(Path::parent)
	else {
		return Out;
	};

	let Ok(Text) = Hosted::Scan::File::Text(
		&Configuration.join("Generated/Rest/EffectClaims.rs"),
	) else {
		return Out;
	};

	let Ok(Parsed) = syn::parse_file(&Text) else {
		return Out;
	};

	let mut Saw_Rows = false;

	let mut Rows_Array:Option<&syn::ExprArray> = None;

	let mut Builds_Rows = false;

	let mut Strings:Option<Vec<String>> = None;

	let mut Domain_Column:Option<Vec<usize>> = None;

	let mut Method_Column:Option<Vec<usize>> = None;

	let mut Kind_Column:Option<Vec<usize>> = None;

	for Item in &Parsed.items {
		let Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident == "Rows" {
			Saw_Rows = true;

			Rows_Array = super::super::Syntax::Array::Fn(&Constant.expr);

			Builds_Rows =
				Rows_Array.is_none() && Builds_Rows_Fn(&Constant.expr);
		} else if Constant.ident == "STRINGS" {
			Strings = String_Array(&Constant.expr);
		} else if Constant.ident == "ROW_DOMAIN" {
			Domain_Column = Index_Array(&Constant.expr);
		} else if Constant.ident == "ROW_METHOD" {
			Method_Column = Index_Array(&Constant.expr);
		} else if Constant.ident == "ROW_KIND" {
			Kind_Column = Index_Array(&Constant.expr);
		}
	}

	if !Saw_Rows {
		return Out;
	}

	if let Some(Array) = Rows_Array {
		for Element in &Array.elems {
			let Expr::Tuple(Tuple) = Element else {
				continue;
			};

			let Parts:Vec<String> = Tuple
				.elems
				.iter()
				.filter_map(super::super::Pattern::Literal::Fn)
				.collect();

			if Parts.len() != 3 {
				continue;
			}

			let Some(Kind) = Kind_From(&Parts[2]) else {
				continue;
			};

			Push_Row(&mut Out, Parts[0].clone(), Parts[1].clone(), Kind);
		}

		return Out;
	}

	if Builds_Rows {
		let (
			Some(Strings),
			Some(Domain_Column),
			Some(Method_Column),
			Some(Kind_Column),
		) = (Strings, Domain_Column, Method_Column, Kind_Column)
		else {
			return Out;
		};

		for Index in 0..Domain_Column.len() {
			let Some(Domain_Index) = Domain_Column.get(Index).copied() else {
				continue;
			};

			let Some(Method_Index) = Method_Column.get(Index).copied() else {
				continue;
			};

			let Some(Kind_Index) = Kind_Column.get(Index).copied() else {
				continue;
			};

			let Some(Domain) = Strings.get(Domain_Index).cloned() else {
				continue;
			};

			let Some(Method) = Strings.get(Method_Index).cloned() else {
				continue;
			};

			let Some(Kind_Text) = Strings.get(Kind_Index) else {
				continue;
			};

			let Some(Kind) = Kind_From(Kind_Text) else {
				continue;
			};

			Push_Row(&mut Out, Domain, Method, Kind);
		}
	}

	Out
}

/// Whether the expression is `&Build_Rows()` (or a reference to it).
fn Builds_Rows_Fn(Expression:&Expr) -> bool {
	match Expression {
		Expr::Reference(Each) => Builds_Rows_Fn(&Each.expr),

		Expr::Call(Each) => {
			match &*Each.func {
				Expr::Path(Path) => Path.path.is_ident("Build_Rows"),

				_ => false,
			}
		},

		_ => false,
	}
}

/// The string literals of one const array.
fn String_Array(Expression:&Expr) -> Option<Vec<String>> {
	let Array = super::super::Syntax::Array::Fn(Expression)?;

	Array
		.elems
		.iter()
		.map(super::super::Pattern::Literal::Fn)
		.collect()
}

/// The unsigned integer literals of one const array.
fn Index_Array(Expression:&Expr) -> Option<Vec<usize>> {
	let Array = super::super::Syntax::Array::Fn(Expression)?;

	Array.elems.iter().map(Index_Literal).collect()
}

/// One unsigned integer literal.
fn Index_Literal(Expression:&Expr) -> Option<usize> {
	match Expression {
		Expr::Lit(Each) => {
			match &Each.lit {
				syn::Lit::Int(Value) => Value.base10_parse::<usize>().ok(),

				_ => None,
			}
		},

		_ => None,
	}
}

/// One recognised claim kind.
fn Kind_From(Text:&str) -> Option<&'static str> {
	match Text {
		"Exact" => Some("Exact"),

		"Prefix" => Some("Prefix"),

		"Suffix" => Some("Suffix"),

		"Gate" => Some("Gate"),

		_ => None,
	}
}

/// Append one decoded claim row to its domain bucket.
fn Push_Row(
	Out:&mut BBTreeMap<String, Vec<(String, &'static str)>>,

	Domain:String,

	Method:String,

	Kind:&'static str,
) {
	Out.entry(Domain)
		.or_insert_with(Vec::new)
		.push((Method, Kind));
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use syn::{Expr, Item};
