//! # Test::Substitute::Materialize::Module::SameNameIsForwardedBare: a same-name export is re-exported bare and the default is forwarded

/// A same-name export is re-exported bare and the default is forwarded.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Fn(&Shared()),
		Substitute::Type::Materialization::TypeMaterialization::Ok {
			Specifier: "../../../../platform/ipc/electron-browser/\
			           CELSharedProcessService.js"
				.to_string(),

			Source: concat!(
				"export { SharedProcessService } from \
				 \"../../../../platform/ipc/electron-browser/\
				 CELSharedProcessService.js\";\n",
				"export { default } from \
				 \"../../../../platform/ipc/electron-browser/\
				 CELSharedProcessService.js\";\n",
			)
			.to_string(),
		}
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
