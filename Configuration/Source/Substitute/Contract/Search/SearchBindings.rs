//! # Substitute::Contract::Search::SearchBindings

use crate::Substitute::Type;


/// The names the search provider forwards, shared by both variants.
pub(crate) fn Fn() -> Vec<Type::ExportBinding::Struct> {
	vec![
		Type::ExportBinding::Struct {
			Original:"RemoteSearchService".to_string(),

			Replacement:"RemoteSearchService".to_string(),
		},
		Type::ExportBinding::Struct {
			Original:"LocalFileSearchWorkerClient".to_string(),

			Replacement:"LocalFileSearchWorkerClient".to_string(),
		},
	]
}
