//! # Replace::Package::Rules: the rules implied by one difference of layout

/// The rules implied by one difference of layout.
pub fn Fn(Root:&PackageRoot) -> Vec<Rule> {
	let mut Each:Vec<Rule> = Vec::new();

	for Package in Packages {
		Each.push(Rule {
			Find:format!("'{}{}'", Root.Original, Package),

			With:format!("'{}{}'", Root.Selected, Package),
		});
	}

	Each
}

use crate::Replace::Literal::Rule::Struct as Rule;

use super::PackageRoot::Struct as PackageRoot;
use super::Packages::Const as Packages;
