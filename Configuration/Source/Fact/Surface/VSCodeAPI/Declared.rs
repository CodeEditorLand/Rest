//! # Fact::Surface::VSCodeAPI::Declared: declared API surfaces from the schema model
//!
//! ## Contract
//!
//! - `Fn(<Model>) -> Vec<Store::Inventory::Surface::Type>`: every declared
//!   `vscode.<namespace>.<member>` API function from `Schema::Shape::Model.API`
//!   as a `Store::Inventory::Surface` row with plane `RendererExtHost`,
//!   mechanism `vscode-api`, key `<namespace>.<member>`, derivation
//!   `oxc:vscode-declared`, status `Derived`, provider `Unknown` and a
//!   signature built from the first source-order overload.
//! - `MUST` keep one declared row per `<namespace>.<member>` key.
//!
//! ## Limits
//!
//! - Declared rows have no line or file span; their `Source` is the declaration
//!   file name `vscode.d.ts`.

/// Collect the declared `vscode.<namespace>.<member>` API functions.
pub fn Fn(
	Model: &crate::Schema::Shape::Model::ShapeModelRow,
) -> Vec<Store::Inventory::Surface::Type> {
	let mut Out: Vec<Store::Inventory::Surface::Type> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for API in &Model.API {
		let Key = format!("{}.{}", API.Namespace, API.Name);

		if !Seen.insert(Key.clone()) {
			continue;
		}

		let Plane = String::from("RendererExtHost");

		let Mechanism = String::from("vscode-api");

		Out.push(Store::Inventory::Surface::Type {
			Derivation: String::from("oxc:vscode-declared"),

			ID: Store::Inventory::Surface::ID_Of::Fn(
				&Plane, &Mechanism, &Key, "",
			),

			Key,

			Mechanism,

			Method: String::new(),

			Owner: String::new(),

			Plane,

			Provider: String::from("Unknown"),

			Signature: Declared_Signature::Fn(API),

			Source: String::from("vscode.d.ts"),

			Status: String::from("Derived"),
		});
	}

	Out
}

use bbtree::unsync::BBTreeSet;

use super::Declared_Signature;
