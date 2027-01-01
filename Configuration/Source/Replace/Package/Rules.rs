//! # Replace::Package::Rules: the rules implied by one difference of layout

/// The rules implied by one difference of layout.
pub fn Fn(Root: &PackageRoot) -> Vec<Rule> {
	let mut Each: Vec<Rule> = Vec::new();

	for Package in Packages {
		Each.push(Rule {
			Find: format!("'{}{}'", Root.Original, Package),

			With: format!("'{}{}'", Root.Selected, Package),
		});
	}

	Each
}

use crate::Replace::Literal::Rule::LiteralRuleRow as Rule;
use super::{
	PackageRoot::PackagePackageRoot as PackageRoot,
	Packages::Const as Packages,
};
