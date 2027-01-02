//! # Rewrite::Pass::Telemetry::Tests::telemetry_appender_guard_rewrites_once: the guard rewrites both anchors once, keeps `track`, and refuses unrelated text without inventing an anchor

const Original: &str = concat!(
	"export class AbstractOneDataSystemAppender {\n",
	"\t_withAIClient(callback) {\n",
	"\t\tthis._asyncAiCore.then((aiClient) => {\n",
	"\t\t\tcallback(aiClient);\n",
	"\t\t}, (err) => {\n",
	"\t\t\tonUnexpectedError(err);\n",
	"\t\t\tconsole.error(err);\n",
	"\t\t});\n",
	"\t}\n",
	"\tlog(eventName, data) {\n",
	"\t\ttry {\n",
	"\t\t\tthis._withAIClient((aiClient) => {\n",
	"\t\t\t\taiClient.pluginVersionString = validatedData?.properties.version ?? \"Unknown\";\n",
	"\t\t\t\taiClient.track({\n",
	"\t\t\t\t\tname\n",
	"\t\t\t\t});\n",
	"\t\t\t});\n",
	"\t\t} catch {}\n",
	"\t}\n",
	"}\n",
);

/// The guard rewrites both anchors once, keeps `track`, and refuses unrelated
/// text without inventing an anchor.
#[test]
fn telemetry_appender_guard_rewrites_once() {
	match Guard(Original) {
		Outcome::Rewritten(Each) => {
			assert!(
				Each.contains("}).catch((err) => {"),
				"the derived promise carries a rejection handler"
			);

			assert!(
				Each.contains("Object.getOwnPropertyDescriptor"),
				"the assignment feature-detects the descriptor"
			);

			assert!(
				Each.contains("Object.isExtensible(aiClient)"),
				"an absent descriptor only assigns to an extensible client"
			);

			assert!(
				Each.contains("aiClient.track({"),
				"tracking still follows a skipped assignment"
			);

			assert!(
				!Each.contains(
					"aiClient.pluginVersionString = validatedData?.properties.version ?? \"Unknown\";"
				),

				"the unguarded assignment is gone"
			);

			assert_eq!(
				Each.matches("aiClient.pluginVersionString = version;").count(),
				1,
				"the guarded assignment is installed once"
			);

			assert_eq!(
				Guard(&Each),
				Outcome::AlreadyPresent,
				"a second run is a no-op"
			);
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}

	assert_eq!(
		Guard("const unrelated = true;\n"),
		Outcome::Absent,
		"text without either anchor is refused"
	);
}

/// A module compiled before the guard existed carries the old pass marker but
/// still has the unguarded appender; the pass repairs it without adding a
/// second marker, then reports it unchanged.
#[test]
fn telemetry_marked_appender_is_repaired_once() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-telemetry-appender-{}", std::process::id()));

	let Path = Dir.join("vs/platform/telemetry/common/1dsAppender.js");

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(Path.parent().unwrap()).unwrap();

	std::fs::write(&Path, format!("{Marker}\n{Original}")).unwrap();

	let First = Files(&Dir, false);

	assert_eq!(First.Written.len(), 1, "the old marked module is repaired");

	assert_eq!(First.Unchanged, 0);

	let Text = std::fs::read_to_string(&Path).unwrap();

	assert_eq!(Text.matches(Marker).count(), 1, "the marker is not doubled");

	assert!(
		Text.contains("}).catch((err) => {")
			&& Text.contains("Object.getOwnPropertyDescriptor"),
		"the repaired module carries both guarded shapes"
	);

	let Second = Files(&Dir, false);

	assert_eq!(Second.Written.len(), 0, "second run is a no-op");

	assert_eq!(Second.Unchanged, 1);

	let _ = std::fs::remove_dir_all(&Dir);
}

use std::path::{Path, PathBuf};

use crate::Rewrite::{
	Contract::Outcome::ContractOutcomeEnumType as Outcome,
	Pass::Telemetry::{
		Appender::Guard,
		Files::Fn as Files,
		Marker::Const as Marker,
	},
};
