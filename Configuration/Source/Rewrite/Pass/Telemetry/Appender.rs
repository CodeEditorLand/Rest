//! # Rewrite::Pass::Telemetry::Appender: keep 1DS logging alive on a getter-only pluginVersionString
//!
//! ## Contract
//!
//! - `Guard(Text: &str) -> Outcome`: rewrites the compiled
//!   `vs/platform/telemetry/common/1dsAppender.js` so `log` feature-detects the
//!   `pluginVersionString` descriptor before assigning it (inside a `try`/
//!   `catch`) and so the promise returned by `_asyncAiCore.then(...)` carries
//!   its own rejection handler. `aiClient.track(...)` still runs after a
//!   skipped or failed assignment.
//! - `MUST` be idempotent: text that carries both guarded shapes and neither
//!   original anchor answers `AlreadyPresent` (mechanism: `Text.contains`
//!   checks on the exact emitted shapes before any replacement).
//! - Refuses text without either original anchor and without both guarded
//!   shapes as `Absent`; a module with only one original anchor still has that
//!   anchor repaired and the other left untouched.
//!
//! ## Limits
//!
//! - Matches the exact emitted JavaScript of the compiled 1DS appender; a
//!   compile that emits a different shape is reported `Absent` rather than
//!   guessed at.
//! - Does not parse the module or check its path; `Files` selects the one owned
//!   module and stamps the pass marker.
//!
//! Because: the real `@microsoft/1ds-core-js` `AppInsightsExtCore` exposes
//! `pluginVersionString` as a getter-only accessor. Assigning it throws a
//! `TypeError`; the synchronous `try`/`catch` around `_withAIClient` cannot see
//! a throw from the async `.then` callback, so the derived promise rejects
//! unhandled even though telemetry was validated and could still be tracked.

const Promise_Find:&str = concat!(
	"\t\tthis._asyncAiCore.then((aiClient) => {\n",

	"\t\t\tcallback(aiClient);\n",

	"\t\t}, (err) => {\n",

	"\t\t\tonUnexpectedError(err);\n",

	"\t\t\tconsole.error(err);\n",

	"\t\t});\n",
);

const Promise_With:&str = concat!(
	"\t\tthis._asyncAiCore.then((aiClient) => {\n",

	"\t\t\tcallback(aiClient);\n",

	"\t\t}, (err) => {\n",

	"\t\t\tonUnexpectedError(err);\n",

	"\t\t\tconsole.error(err);\n",

	"\t\t}).catch((err) => {\n",

	"\t\t\tonUnexpectedError(err);\n",

	"\t\t\tconsole.error(err);\n",

	"\t\t});\n",
);

const Log_Find:&str = concat!(
	"\t\t\tthis._withAIClient((aiClient) => {\n",

	"\t\t\t\taiClient.pluginVersionString = validatedData?.properties.version ?? \"Unknown\";\n",

	"\t\t\t\taiClient.track({\n",
);

const Log_With:&str = concat!(
	"\t\t\tthis._withAIClient((aiClient) => {\n",

	"\t\t\t\tconst version = validatedData?.properties.version ?? \"Unknown\";\n",

	"\t\t\t\ttry {\n",

	"\t\t\t\t\tlet target = aiClient;\n",

	"\t\t\t\t\tlet descriptor;\n",

	"\t\t\t\t\twhile (target && !(descriptor = Object.getOwnPropertyDescriptor(target, \"pluginVersionString\"))) {\n",

	"\t\t\t\t\t\ttarget = Object.getPrototypeOf(target);\n",

	"\t\t\t\t\t}\n",

	"\t\t\t\t\tif (descriptor ? (typeof descriptor.set === \"function\" || descriptor.writable === true) : Object.isExtensible(aiClient)) {\n",

	"\t\t\t\t\t\taiClient.pluginVersionString = version;\n",

	"\t\t\t\t\t}\n",

	"\t\t\t\t} catch {\n",

	"\t\t\t\t\t// A read-only pluginVersionString (1DS AppInsightsExtCore getter-only) must not stop tracking.\n",

	"\t\t\t\t}\n",

	"\t\t\t\taiClient.track({\n",
);

/// Guard the plugin-version assignment and the async callback promise.
pub fn Guard(Text:&str) -> Outcome {

	let Promise_Present = Text.contains(Promise_Find);

	let Log_Present = Text.contains(Log_Find);

	if !Promise_Present && !Log_Present {
		return match Text.contains(Promise_With) && Text.contains(Log_With) {
			true => Outcome::AlreadyPresent,

			false => Outcome::Absent,
		};
	}

	let mut Next = Text.to_string();

	if Promise_Present {
		Next = Next.replacen(Promise_Find, Promise_With, 1);
	}

	if Log_Present {
		Next = Next.replacen(Log_Find, Log_With, 1);
	}

	Outcome::Rewritten(Next)
}

use crate::Rewrite::Contract::Outcome::ContractOutcomeEnumType as Outcome;
