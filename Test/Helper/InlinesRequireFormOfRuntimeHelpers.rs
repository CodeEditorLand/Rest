//! # Test::Helper::InlinesRequireFormOfRuntimeHelpers: the CommonJS require form the server emitter also produces is inlined rather than left as a `require` call inside ESM output

/// The CommonJS require form the server emitter also produces is inlined
/// rather than left as a `require` call inside ESM output.
#[test]
pub fn Fn() {
	let Out = Inline::Runtime::Fn::Fn("var _decorateParam = require(\"@oxc-project/runtime/helpers/decorateParam\");\nclass Service {}\n".to_string());

	assert!(!Out.contains("oxc-project"), "no helper require remains: {Out}");

	assert!(
		Out.contains("function _decorateParam(paramIndex"),
		"the parameter-decorator helper is defined: {Out}"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::{Compiler, Configuration, Inline};

use crate::Support::{Emitted::Fn as Emitted, Fixture::Fn as Fixture};
