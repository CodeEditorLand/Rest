//! # Test::Configure::Support::Source: a registration shaped like `editorOptions.js`

/// A registration shaped like `editorOptions.js`.
pub const Const: &str = concat!(
	"register(new EditorBooleanOption(\n",
	"    44,\n",
	"    'editContext',\n",
	"    true,\n",
	"    { description: 'x' }\n",
	"));\n",
);

use LibraryRest::Configure;

use crate::Support::Schema::Const as Schema;
