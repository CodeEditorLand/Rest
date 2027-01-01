//! # Define::Rules: build fold rules from the store's Freeze rows

/// Build fold rules from the store's `Freeze` rows.
///
/// `Platform` and `Define` rows fold a bare import binding: `Target` names the
/// module, `Key` the export and `Value` the literal. `Product` and `Folder`
/// rows fold a member read on the product default import:
/// `product.<Key>` becomes `Value`. Other kinds (`Exclude`, `Configure`,
/// `Substitute`) belong to other families, not identifier folds.
///
/// `Variant` scopes the rows to one `Freeze` variant (`For_Variant`); `None`
/// reads every row.
///
/// The source is normalised to the import tail (`vs/base/common/platform` ->
/// `base/common/platform.js`) so a compiled relative import matches it.
///
/// # Errors
///
/// Returns the store's error message when the `Freeze` rows cannot be read.
pub fn Fn(
	Store: &std::path::Path,

	Variant: Option<&str>,
) -> Result<Vec<Rule>, String> {
	if !Store.is_file() {
		return Ok(Vec::new());
	}

	let Rows = match Variant {
		Some(Each) => Store::Build::Freeze::For_Variant::Fn(Store, Each)?,

		None => Store::Build::Freeze::Read(Store)?,
	};

	let mut Out: Vec<Rule> = Vec::new();

	for Each in Rows {
		match Each.Kind.as_str() {
			"Platform" | "Define" => {
				// A `Define` whose target is `global` names an ambient
				// identifier (`__DEV__`) rather than a module export.
				if Each.Kind == "Define" && Each.Target == "global" {
					Out.push(Rule {
						Export: String::new(),

						Global: Each.Key.clone(),

						Literal: Each.Value.clone(),

						Member: String::new(),

						Object: String::new(),

						Source: String::new(),
					});
				} else {
					let Source = match Each.Target.ends_with(".js") {
						true => Each.Target.clone(),

						false => format!("{}.js", Each.Target),
					};

					let Source = Source.trim_start_matches("vs/").to_string();

					Out.push(Rule {
						Export: Each.Key.clone(),

						Global: String::new(),

						Literal: Each.Value.clone(),

						Member: String::new(),

						Object: String::new(),

						Source,
					});
				}
			},

			"Product" | "Folder" => {
				Out.push(Rule {
					Export: String::from("default"),

					Global: String::new(),

					Literal: Each.Value.clone(),

					Member: Each.Key.clone(),

					Object: String::new(),

					Source: String::from("product/common/product.js"),
				});

				// The DI-injected service read: `this.productService.<Key>`.
				Out.push(Rule {
					Export: String::new(),

					Global: String::new(),

					Literal: Each.Value.clone(),

					Member: Each.Key.clone(),

					Object: String::from("this.productService"),

					Source: String::new(),
				});

				// The parameter/local holding the same service: every
				// `productService` declaration in the tree is either a DI
				// parameter or `{ ...product }`, so the field is the same.
				Out.push(Rule {
					Export: String::new(),

					Global: String::new(),

					Literal: Each.Value.clone(),

					Member: Each.Key.clone(),

					Object: String::from("productService"),

					Source: String::new(),
				});
			},

			_ => {
				continue;
			},
		}
	}

	Out.sort_by(|A, B| {
		(&A.Source, &A.Export, &A.Member, &A.Object, &A.Global, &A.Literal).cmp(
			&(
				&B.Source, &B.Export, &B.Member, &B.Object, &B.Global,
				&B.Literal,
			),
		)
	});

	Out.dedup_by(|A, B| {
		A.Source == B.Source
			&& A.Export == B.Export
			&& A.Member == B.Member
			&& A.Object == B.Object
			&& A.Global == B.Global
			&& A.Literal == B.Literal
	});

	Ok(Out)
}

use super::Rule::DefineRuleRow as Rule;
