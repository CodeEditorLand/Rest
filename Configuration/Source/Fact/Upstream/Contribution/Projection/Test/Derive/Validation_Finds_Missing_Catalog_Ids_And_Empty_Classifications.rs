//! # Fact::Upstream::Contribution::Projection::Test::Derive::Validation_Finds_Missing_Catalog_Ids_And_Empty_Classifications: derive validation test: finds missing catalog ids and empty classifications

#[test]
pub fn Fn() {
	let mut Findings: Vec<Finding> = Vec::new();

	let Commands = vec![Row::Command::Struct {
		ID: String::from("sample.command"),
		..Row::Command::Struct::default()
	}];

	let mut Catalog: BBTreeSet<String> = BBTreeSet::new();

	Catalog.insert(String::from("sample.command"));

	Catalog.insert(String::from("sample.catalogOnly"));

	Fold::Validate_Dispatch::Fn(&Commands, &Catalog, &mut Findings);

	assert!(Findings.iter().any(|Each| {
		Each.Code == "MissingCatalogCommand" && Each.Severity == "Error"
	}));

	assert!(Findings.iter().any(|Each| {
		Each.Code == "UnknownCommandSide" && Each.Severity == "Error"
	}));

	assert!(Findings.iter().any(|Each| {
		Each.Code == "UnknownCommandDispatch" && Each.Severity == "Error"
	}));
}

use bbtree::unsync::BBTreeSet;

use super::super::super::{super::ConfigurationModel::Finding, Fold, Row};
