//! # Substitute::Contract::Search::SearchBindings: the names the search provider forwards, shared by both variants

/// The names the search provider forwards, shared by both variants.
pub(crate) fn Fn() -> Vec<Type::ExportBinding::TypeExportBinding> {
	vec![
		Type::ExportBinding::TypeExportBinding {
			Original: "RemoteSearchService".to_string(),

			Replacement: "RemoteSearchService".to_string(),
		},
		Type::ExportBinding::TypeExportBinding {
			Original: "LocalFileSearchWorkerClient".to_string(),

			Replacement: "LocalFileSearchWorkerClient".to_string(),
		},
	]
}

use crate::Substitute::Type;
