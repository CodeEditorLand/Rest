/// A contract missing its provider is refused with its reason and leaves the
/// module alone.
#[test]
pub fn Fn() {
	let Root = Root("Unmaterialisable");

	let Path = Write(&Root, "export class A {}\n");

	let Mutated = vec![Substitute::Type::Substitution::Struct {
		Identity:"Test.NoProvider".to_string(),

		OriginalModule:Module.to_string(),

		ProviderModule:String::new(),

		Exports:vec![Substitute::Type::ExportBinding::Struct {
			Original:"A".to_string(),

			Replacement:"A".to_string(),
		}],

		Service:"testService",

		Surface:Substitute::Type::Surface::Enum::Export,

		IncludeDefault:false,
	}];

	let Report = Apply::Fn::Fn(&Root, &Mutated);

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Refused.len(), 1);

	assert_eq!(
		Report.Refused[0].Reason,
		"a substitution needs both an original module and a provider"
	);

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		"export class A {}\n"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Root::Fn as Root;
use crate::Support::Module::Const as Module;
use crate::Support::Selected::Fn as Selected;
use crate::Support::Write::Fn as Write;
