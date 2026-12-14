//! # Helper: the runtime helpers the emitter imports
//!
//! ## What this is
//!
//! The four helper modules OXC emits imports for - `decorate`, `decorateParam`,
//! `decorateMetadata`, `usingCtx` - carried as compiled JavaScript and inlined
//! into the module that uses them.
//!
//! ## Why it exists
//!
//! OXC compiles legacy decorators by calling helper functions and importing
//! them from `@oxc-project/runtime`; its inline mode is `unreachable!` in every
//! available version, and that package exists in no `node_modules` here. So a
//! quarter of the emitted tree imported a module nobody provides.
//!
//! Inlining is what `tsc` does, and it removes the whole dependency: no helper
//! directory in the output, no specifier to rewrite, no relative depth to
//! compute, and nothing for a consumer to resolve.
//!
//! The call convention is not guessed - it is read off the emitter's own
//! output:
//!
//! ```js
//! Service = _decorate([sealed, _decorateParam(0, Inject())], Service);
//! ```
//!
//! ## What it refuses
//!
//! - A partial substitution: an import of a helper is replaced by that helper's
//!   definition, and an import of anything else is left exactly as emitted.
//! - A source that is not JavaScript: the definitions are compiled at build
//!   time from the typed sources in `Source/Helper`, so no annotation can reach
//!   a runtime.

/// The helpers the emitter can import.
pub const Names:[&str; 4] =
	["decorate", "decorateParam", "decorateMetadata", "usingCtx"];

/// The module name OXC emits, per helper.
pub fn Emitted(Name:&str) -> String {
	format!("@oxc-project/runtime/helpers/{}", Name)
}

/// Replace every helper import with the helper's own definition.
pub fn Inline(Code:String) -> String {
	let mut Out = String::with_capacity(Code.len() + 2048);

	for Line in Code.lines() {
		match Imported(Line) {
			Some((Name, Local)) => {
				Out.push_str(&Definition(Name, Local));

				Out.push('\n');
			},

			None => {
				Out.push_str(Line);

				Out.push('\n');
			},
		}
	}

	Out
}

/// The helper and local name an import line names, when it names one.
fn Imported(Line:&str) -> Option<(&'static str, String)> {
	let Line = Line.trim();

	if !Line.starts_with("import ") {
		return None;
	}

	for Name in Names {
		if Line.contains(&format!("\"{}\"", Emitted(Name))) {
			// `import <Local> from "<module>";`
			let Local = Line
				.trim_start_matches("import ")
				.split_whitespace()
				.next()?
				.to_string();

			return Some((Name, Local));
		}
	}

	None
}

/// The definition of one helper, under the local name the emitter chose.
fn Definition(Name:&str, Local:String) -> String {
	let Source = match Names.iter().position(|Each| *Each == Name) {
		Some(Index) => Sources[Index],

		None => return String::new(),
	};

	// esbuild emits the function and then a trailing
	// `export { _name as default };`, so the export is cut where it starts
	// rather than assumed to be a prefix. Inlining two helpers into one module
	// would otherwise declare `default` twice.
	let Body = match Source.find("\nexport {") {
		Some(Index) => &Source[..Index],

		None => {
			Source
				.trim_start()
				.strip_prefix("export default ")
				.unwrap_or(Source)
		},
	};

	// The emitter names the local after the helper, but the definition is
	// renamed to whatever the import asked for rather than assuming it.
	let Canonical = format!("function _{}", Name);

	// `Canonical` ends at the name; the rest of the body starts at the
	// parameter list, so the slice begins exactly there.
	match Body.starts_with(&Canonical) {
		true => format!("function {}{}", Local, &Body[Canonical.len()..]),

		false => Body.to_string(),
	}
}

/// The helper sources, in the order of `Names`.
///
/// Each is compiled from the typed `.ts` beside this module by the build
/// script, so what is carried here is JavaScript rather than source with
/// annotations.
const Sources:[&str; 4] = [
	include_str!(concat!(env!("OUT_DIR"), "/Helper/decorate.js")),
	include_str!(concat!(env!("OUT_DIR"), "/Helper/decorateParam.js")),
	include_str!(concat!(env!("OUT_DIR"), "/Helper/decorateMetadata.js")),
	include_str!(concat!(env!("OUT_DIR"), "/Helper/usingCtx.js")),
];
