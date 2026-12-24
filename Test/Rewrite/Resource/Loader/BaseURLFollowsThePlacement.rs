use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// The loader replacement follows the supplied placement's application path.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::ReplacementFor::Fn(&Rewrite::Contract::Placement::Struct {
			Application:"/App/",

			Extension:"/Ext/",

			Scheme:"vscode-file://vscode-app/",

			FileScheme:"file:///",
		}),
		"new URL(location.origin + \"/App/\")"
	);
}
