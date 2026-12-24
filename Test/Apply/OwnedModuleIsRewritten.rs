use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Root::Fn as Root;
use crate::Support::Module::Const as Module;
use crate::Support::Selected::Fn as Selected;
use crate::Support::Write::Fn as Write;

/// An owned module is replaced with the re-export of the selected contract.
#[test]
pub fn Fn() {
	let Root = Root("Rewrite");

	let Path = Write(&Root, "export class ElectronIPCMainProcessService {}\n");

	let Report = Apply::Fn::Fn(&Root, &Selected());

	assert_eq!(Report.Written, vec![Path.clone()]);

	assert_eq!(Report.Unchanged, 0);

	assert!(Report.Refused.is_empty());

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		concat!(
			"export { TauriMainProcessService as \
			 ElectronIPCMainProcessService } ",
			"from \"./TauriMainProcessService.js\";\n",
		)
	);
}
