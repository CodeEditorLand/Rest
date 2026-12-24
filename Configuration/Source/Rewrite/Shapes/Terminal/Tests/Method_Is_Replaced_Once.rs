//! # Rewrite::Shapes::Terminal::Tests::Method_Is_Replaced_Once

use crate::Rewrite::Shapes::Terminal::Marker::Const as Marker;
use crate::Rewrite::Shapes::Terminal::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Terminal::Apply::Fn as Apply;


	/// The method is replaced once and a second run is `Satisfied`.
	#[test]
	fn Method_Is_Replaced_Once() {
		let Module = "vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js";

		let Out = match Apply(
			Module,
			"class LocalTerminalBackend {\n\tasync _connectToDirectProxy() {\n\t\tawait acquirePort();\n\t}\n\tother() {}\n}\n",
		) {
			Some(Effect::Rewritten(Each)) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

		assert!(Out.contains(Marker));

		assert!(Out.contains("_localPtyService"));

		assert!(Out.contains("other() {}"));

		assert_eq!(Apply(Module, &Out), Some(Effect::Satisfied));
	}
