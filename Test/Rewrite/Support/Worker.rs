//! # Test::Rewrite::Support::Worker: a module that names a worker entry relative to itself

/// A module that names a worker entry relative to itself.
pub const Const: &str = concat!(
	"const Worker = new URL(\"./extensionHostWorkerMain.ts?esm\", \
	 import.meta.url);\n",
);

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	WorkerModule::Const as WorkerModule,
};
