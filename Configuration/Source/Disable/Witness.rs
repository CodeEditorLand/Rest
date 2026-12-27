//! # Disable::Witness: the six historic modules, kept as a differential witness

/// The six historic modules, kept as a differential witness.
///
/// These are the paths the retired transform pipeline named by hand. They are
/// evidence for comparing the old behaviour with a derived selection, and must
/// not be the production input once the graph is qualified.
pub fn Fn() -> Vec<Selection> {
	vec![
		Selection {
			Subject:Subject::Capability("UpdateDelivery".to_string()),

			Module:"workbench/contrib/update/browser/update.contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("UpdateDelivery".to_string()),

			Module:"workbench/contrib/update/electron-browser/update.\
			        contribution.js"
				.to_string(),
		},
		// Kept in the historic witness, but `Server::Product::Resolve` retains
		// both issue contribution modules: they register the workbench issue
		// services that retained extension actions inject.
		Selection {
			Subject:Subject::Capability("IssueReporter".to_string()),

			Module:"workbench/contrib/issue/browser/issue.contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("IssueReporter".to_string()),

			Module:"workbench/contrib/issue/electron-browser/issue.\
			        contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("SettingsSync".to_string()),

			Module:"workbench/contrib/userDataSync/browser/userDataSync.\
			        contribution.js"
				.to_string(),
		},
		Selection {
			Subject:Subject::Capability("ProcessExplorer".to_string()),

			Module:"workbench/contrib/processExplorer/electron-browser/\
			        processExplorer.contribution.js"
				.to_string(),
		},
	]
}

use super::{Selection::Struct as Selection, Subject::Enum as Subject};
