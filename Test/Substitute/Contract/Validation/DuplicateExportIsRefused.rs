/// Forwarding the same original export name twice is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Substitute::Type::Substitution::Struct {
			Exports:vec![
				Substitute::Type::ExportBinding::Struct {
					Original:"A".to_string(),

					Replacement:"A".to_string(),
				},
				Substitute::Type::ExportBinding::Struct {
					Original:"A".to_string(),

					Replacement:"B".to_string(),
				},
			],

			Identity:"Test.Duplicate".to_string(),

			IncludeDefault:false,

			OriginalModule:"vs/platform/service.js".to_string(),

			ProviderModule:"vs/platform/Other.js".to_string(),

			Service:"testService",

			Surface:Substitute::Type::Surface::Enum::Export,
		}),
		"a substitution must not forward one export name twice"
	);
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
