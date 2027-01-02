//! # Test::Extension::EnablementRewriteIsIdempotent: the enablement programs inject both bridges and are idempotent

/// The enablement programs inject both bridges and are idempotent.
#[test]
pub fn Fn() {
	let Text = match LibraryRest::Rewrite::Shapes::Program::Fn(
		"class A {\n	store(key, value, scope, target, external = false) {\n		\
		 return 1;\n	}\n	remove(key, scope, external = false) {\n		return \
		 2;\n	}\n	get(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n	getBoolean(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n	getNumber(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n	getObject(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n}\n",
		LibraryRest::Rewrite::Shapes::Program::Marker::Enablement_Marker::Const,

		LibraryRest::Rewrite::Shapes::Program::Enablement::Enablement::Fn(),
	) {
		LibraryRest::Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

		_ => panic!("expected the rewrite to apply"),
	};

	assert_eq!(Text.matches("extensions:setDisabled").count(), 2);

	match LibraryRest::Rewrite::Shapes::Program::Fn(
		&Text,

		LibraryRest::Rewrite::Shapes::Program::Marker::Enablement_Marker::Const,

		LibraryRest::Rewrite::Shapes::Program::Enablement::Enablement::Fn(),
	) {
		LibraryRest::Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent => {},

		_ => panic!("expected the second run to be already present"),
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::{
	Artifact::Server::Candidate::Excluded::Fn as Excluded,
	Extension::Catalog,
	Layout,
};
