//! # Fact::VSCodeAPI: `vscode.<namespace>.<member>` reads as surfaces
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>, <Relative>) -> Vec<Store::Surface::Type>`: every
//!   `vscode.<namespace>.<member>` member read as a `Store::Surface` row with
//!   plane `RendererExtHost`, mechanism `vscode-api`, key
//!   `<namespace>.<member>` and source `<Relative>:<line>`.
//! - `Declared(<Model>) -> Vec<Store::Surface::Type>`: every declared
//!   `vscode.<namespace>.<member>` API function from `Schema::Model.API` as a
//!   `Store::Surface` row with plane `RendererExtHost`, mechanism `vscode-api`,
//!   key `<namespace>.<member>`, derivation `oxc:vscode-declared`, status
//!   `Derived`, provider `Unknown` and a signature built from the first
//!   source-order overload's parameters and return type.
//! - `MUST` record the line of the member expression (mechanism:
//!   `Match::Extract::Index`).
//! - `MUST` keep one declared row per `<namespace>.<member>` key: overloads
//!   share the key, so the first source-order overload supplies the signature.
//! - Refuses a member read whose receiver is not `vscode.<namespace>` as a row
//!   (mechanism: nested match on static member expressions).
//!
//! ## Limits
//!
//! - Does not filter test fixtures.
//! - Only static member expressions of depth two below the `vscode` identifier
//!   are recorded; a deeper chain records its inner two-level member.
//! - Leaves `Owner` empty and `Provider` `Unknown`; `Method` and `Signature`
//!   are empty.
//! - Declared rows have no line or file span in `Schema::Model.API`; their
//!   `Source` is the declaration file name `vscode.d.ts`.
//!
//! Because: the extension API is the declared universe of what extensions can
//! call; as rows it joins to the schema and provider state.

use oxc_ast::ast::{Expression, StaticMemberExpression};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the `vscode.<namespace>.<member>` reads from one parsed program.
pub fn From(
	Text:&str,

	Program:&oxc_ast::ast::Program<'_>,

	Relative:&str,
) -> Vec<Store::Surface::Type> {
	let mut Collector = Collector {
		Lines:crate::Fact::Match::Extract::Index::Struct::New(Text),

		Out:Vec::new(),

		Relative,

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// Collect the declared `vscode.<namespace>.<member>` API functions.
pub fn Declared(Model:&crate::Schema::Model) -> Vec<Store::Surface::Type> {
	let mut Out:Vec<Store::Surface::Type> = Vec::new();

	let mut Seen:std::collections::HashSet<String> =
		std::collections::HashSet::new();

	for API in &Model.API {
		let Key = format!("{}.{}", API.Namespace, API.Name);

		if !Seen.insert(Key.clone()) {
			continue;
		}

		let Plane = String::from("RendererExtHost");

		let Mechanism = String::from("vscode-api");

		Out.push(Store::Surface::Type {
			Derivation:String::from("oxc:vscode-declared"),

			ID:Store::Surface::Id_Of(&Plane, &Mechanism, &Key, ""),

			Key,

			Mechanism,

			Method:String::new(),

			Owner:String::new(),

			Plane,

			Provider:String::from("Unknown"),

			Signature:Declared_Signature(API),

			Source:String::from("vscode.d.ts"),

			Status:String::from("Derived"),
		});
	}

	Out
}

/// Build the declared signature `name(params): returns` from one API entry.
fn Declared_Signature(API:&crate::Schema::API::Struct) -> String {
	let Params = API
		.Params
		.iter()
		.map(|Param| {
			format!(
				"{}{}: {}",
				Param.Name,
				if Param.Optional { "?" } else { "" },
				Param.Type
			)
		})
		.collect::<Vec<_>>()
		.join(", ");

	if API.Returns.is_empty() {
		format!("{}({Params})", API.Name)
	} else {
		format!("{}({Params}): {}", API.Name, API.Returns)
	}
}

/// Collects `vscode.<namespace>.<member>` reads as surface rows.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The line index of `Text`.
	Lines:crate::Fact::Match::Extract::Index::Struct,

	/// The module path recorded in each row's `Source`.
	Relative:&'a str,

	/// The surfaces collected so far.
	Out:Vec<Store::Surface::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	/// Record a `vscode.<namespace>.<member>` read as a surface row.
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		if let Expression::StaticMemberExpression(Namespace) = &It.object {
			if let Expression::Identifier(Root) = &Namespace.object {
				if Root.name.as_str() == "vscode" {
					let Key = format!(
						"{}.{}",
						Namespace.property.name.as_str(),
						It.property.name.as_str()
					);

					let Plane = String::from("RendererExtHost");

					let Mechanism = String::from("vscode-api");

					let Line = self.Lines.Line(It.span().start);

					self.Out.push(Store::Surface::Type {
						Derivation:String::from("oxc:vscode-api"),

						ID:Store::Surface::Id_Of(&Plane, &Mechanism, &Key, ""),

						Key,

						Mechanism,

						Method:String::new(),

						Owner:String::new(),

						Plane,

						Provider:String::from("Unknown"),

						Signature:String::new(),

						Source:format!("{}:{Line}", self.Relative),

						Status:String::from("Derived"),
					});
				}
			}
		}

		walk::walk_static_member_expression(self, It);
	}
}
