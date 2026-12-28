//! # Substitute::Contract::Service::AbstractUpdateService

/// The browser workbench update service, replaced by the same Mountain-backed
/// provider.
///
/// The name is kept from the older contract that targeted
/// `vs/platform/update/common/abstractUpdateService.js`; that module is not in
/// the pinned tree. The real browser registration surface is
/// `vs/workbench/services/update/browser/updateService.js`.
pub fn Fn() -> Type::Substitution::Struct {

	Type::Substitution::Struct {
		Exports:Vec::new(),

		Identity:"Rest.AbstractUpdateService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/update/browser/\
		                updateService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/update/common/\
		                CELUpdateService.js"
			.to_string(),

		Service:"updateService",

		Surface:Type::Surface::Enum::Registration,
	}
}

use crate::Substitute::Type;
