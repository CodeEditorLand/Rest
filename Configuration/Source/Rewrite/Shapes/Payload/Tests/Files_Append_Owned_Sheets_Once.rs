//! # Rewrite::Shapes::Payload::Tests::Files_Append_Owned_Sheets_Once


	/// The stylesheet payloads append once to owned CSS files only.
	#[test]
	fn Files_Append_Owned_Sheets_Once() {
		let Root = std::env::temp_dir()
			.join(format!("rest-payload-files-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		let Editor = Root.join("vs/editor/browser/widget/editor.css");

		let Terminal = Root
			.join("vs/workbench/contrib/terminal/browser/media/terminal.css");

		let Other = Root.join("vs/workbench/browser/media/style.css");

		for Path in [&Editor, &Terminal, &Other] {
			std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

			std::fs::write(Path, ".a { color: red; }\n").unwrap();
		}

		let First = Files(&Root, false, false);

		assert_eq!(First.Written.len(), 2);

		assert_eq!(First.Unchanged, 0);

		assert!(
			std::fs::read_to_string(&Editor)
				.unwrap()
		.contains(Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU)
		);

		assert!(
			std::fs::read_to_string(&Terminal)
				.unwrap()
		.contains(Store::Foundation::Vocabulary::Marker::Payload_Terminal_GPU)
		);

		assert!(
			!std::fs::read_to_string(&Other)
				.unwrap()
		.contains(Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU)
		);

		let Second = Files(&Root, false, false);

		assert_eq!(Second.Written.len(), 0);

		assert_eq!(Second.Unchanged, 2);

		let _ = std::fs::remove_dir_all(&Root);
	}

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Apply::Files::Fn as Files;
