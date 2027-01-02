//! # Test::Configure::Support::Schema: a schema object shaped like `terminalConfiguration.js`: the setting id is the property key and `default` is a member of its value

/// A schema object shaped like `terminalConfiguration.js`: the setting id is
/// the property key and `default` is a member of its value.
pub const Const: &str = concat!(
	"export const TerminalConfiguration = {\n",
	"    properties: {\n",
	"        'terminal.integrated.gpuAcceleration': {\n",
	"            type: 'string',\n",
	"            default: 'auto',\n",
	"        },\n",
	"    },\n",
	"};\n",
);

use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
