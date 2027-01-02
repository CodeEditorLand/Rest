//! # Test::Sequential::Support::Barrel: a barrel of two side-effect imports

/// A barrel of two side-effect imports.
pub const Const: &str = concat!("import './a.js';\n", "import './b.js';\n",);

use LibraryRest::Sequential;
