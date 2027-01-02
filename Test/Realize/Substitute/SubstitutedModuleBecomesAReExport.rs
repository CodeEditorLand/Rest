//! # Test::Realize::Substitute::SubstitutedModuleBecomesAReExport: a substituted service module becomes the re-export text

/// A substituted service module becomes the re-export text.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"export class ElectronIPCMainProcessService {}\n",
		),
		Realize::Outcome::RealizeOutcomeEnum::Realized(
			concat!(
				"export { TauriMainProcessService as \
				 ElectronIPCMainProcessService } ",
				"from \"./TauriMainProcessService.js\";\n",
			)
			.to_string()
		)
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
