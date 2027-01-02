//! # Test::Rewrite::Support::Source: the construction as `workbench.js` emits it

/// The construction as `workbench.js` emits it.
pub const Const: &str = concat!(
	"const baseUrl = new URL(\n",
	"    `${fileUriFromPath(configuration2.appRoot, { scheme: \"vscode-file\" \
	 })}/out/`\n",
	");\n",
);

use LibraryRest::Rewrite;

use crate::Support::{
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
