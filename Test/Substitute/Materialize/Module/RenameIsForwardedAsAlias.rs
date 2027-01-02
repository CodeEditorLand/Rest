//! # Test::Substitute::Materialize::Module::RenameIsForwardedAsAlias: a renamed export is re-exported as `Provider as Original`

/// A renamed export is re-exported as `Provider as Original`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Fn(&Electron()),
		Substitute::Type::Materialization::TypeMaterialization::Ok {
			Specifier: "./TauriMainProcessService.js".to_string(),

			Source: concat!(
				"export { TauriMainProcessService as \
				 ElectronIPCMainProcessService } ",
				"from \"./TauriMainProcessService.js\";\n",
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
