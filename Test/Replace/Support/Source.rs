//! # Test::Replace::Support::Source: the four paths, in the form `network.js` emits

/// The four paths, in the form `network.js` emits.
pub const Const: &str = concat!(
	"const builtinExtensionsPath = 'vs/../../extensions';\n",
	"const nodeModulesPath = 'vs/../../node_modules';\n",
	"const nodeModulesAsarPath = 'vs/../../node_modules.asar';\n",
	"const nodeModulesAsarUnpackedPath = \
	 'vs/../../node_modules.asar.unpacked';\n",
);

use LibraryRest::Replace;

use crate::Support::Rule::Fn as Rule;
