use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A module that names a worker entry relative to itself.
pub const Const:&str = concat!(
	"const Worker = new URL(\"./extensionHostWorkerMain.ts?esm\", \
	 import.meta.url);\n",
);
