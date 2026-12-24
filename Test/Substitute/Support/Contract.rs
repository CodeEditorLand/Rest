/// A contract with one binding between two module identities.
pub fn Fn(Original:&str, Provider:&str) -> Substitute::Type::Substitution::Struct {
	Substitute::Type::Substitution::Struct {
		Exports:vec![Substitute::Type::ExportBinding::Struct {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		Identity:"Test".to_string(),

		IncludeDefault:false,

		OriginalModule:Original.to_string(),

		ProviderModule:Provider.to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Enum::Export,
	}
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
