/// An empty original module is refused with its reason.
#[test]
pub fn Fn() {
	match Substitute::Materialize::Fn(&Substitute::Type::Substitution::Struct {
		Exports:vec![Substitute::Type::ExportBinding::Struct {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		Identity:"Test.Empty".to_string(),

		IncludeDefault:false,

		OriginalModule:String::new(),

		ProviderModule:"vs/a.js".to_string(),

		Service:"testService",

		Surface:Substitute::Type::Surface::Enum::Export,
	}) {
		Substitute::Type::Materialization::Enum::Refused { Reason } => {
			assert_eq!(
				Reason,
				"a substitution needs both an original module and a provider"
			);
		},

		Substitute::Type::Materialization::Enum::Ok { .. } => {
			panic!("an empty module must be refused");
		},
	}
}

use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;
