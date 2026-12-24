/// The construction as `workbench.js` emits it.
pub const Const:&str = concat!(
	"const baseUrl = new URL(\n",
	"    `${fileUriFromPath(configuration2.appRoot, { scheme: \"vscode-file\" \
	 })}/out/`\n",
	");\n",
);

use LibraryRest::Rewrite;

use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
