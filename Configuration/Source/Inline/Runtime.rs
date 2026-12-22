//! # Inline::Runtime: the OXC runtime helpers, inlined where they are imported
//!
//! ## Contract
//!
//! - `Fn(<Code>) -> String`: replaces every import of one of the four OXC
//!   runtime helpers (`decorate`, `decorateParam`, `decorateMetadata`,
//!   `usingCtx`) with that helper's definition under the imported local name,
//!   and rewrites the CommonJS `var <Local> = require("@oxc-project/runtime/
//!   helpers/<Name>")` form the server emitter also produces.
//! - `MUST` leave an import or require of anything else exactly as emitted
//!   (mechanism: `Imported` returns `None`).
//! - `MUST` rename the helper definition to the local name the emitter chose
//!   (mechanism: `Canonical` prefix match in `Definition`).
//! - `MUST` cut the helper's export so two inlined helpers do not declare
//!   `default` twice: the trailing `export { ... }` block esbuild emits
//!   (mechanism: `find("\nexport {")`) and the `export default ` keyword OXC's
//!   transpile emits after the doc comment (mechanism: `find("export default
//!   ")`).
//! - Refuses a partial substitution: only the exact helper module specifier is
//!   matched (mechanism: `contains` on the quoted
//!   `@oxc-project/runtime/helpers/...` path).
//!
//! ## Limits
//!
//! - Does not parse JavaScript: it matches single-line default imports by text,
//!   so a multi-line or aliased import is left as emitted.
//! - Assumes the input is JavaScript; annotations cannot reach the runtime
//!   because the helper definitions are compiled at build time from the typed
//!   sources beside this module.
//! - Does not preserve a missing trailing newline: every input line is emitted
//!   with a newline.
//!
//! Implementation detail: `Emitted`, `Imported`, `Definition`, `Names` and
//! `Sources` are read only by `Fn`, so they are private here rather than at
//! their own addresses - one operation over one table of four names.
//!
//! Because: OXC's inline mode is `unreachable!` in every available version and
//! `@oxc-project/runtime` exists in no `node_modules` here; inlining removes
//! the dependency and matches what `tsc` does.

/// The helpers the emitter can import.
const Names:[&str; 4] =
	["decorate", "decorateParam", "decorateMetadata", "usingCtx"];

/// The module name OXC emits, per helper.
fn Emitted(Name:&str) -> String {
	let mut Out = Hosted::Text::Builder::New();

	Out.Text("@oxc-project/runtime/helpers/").Text(Name);

	Out.Finish()
}

/// Replace every runtime import with the definition it names.
pub fn Fn(Code:String) -> String {
	let Lines:Vec<String> = Code
		.lines()
		.map(|Line| {
			match Imported(Line) {
				Some((Name, Local)) => Definition(Name, Local),

				None => Line.to_string(),
			}
		})
		.collect();

	Hosted::Line::Block(&Lines)
}

/// The helper and local name an import or require line names, when it names
/// one.
fn Imported(Line:&str) -> Option<(&'static str, String)> {
	let Line = Line.trim();

	// The emitter produces either `import <Local> from "<module>";` or the
	// CommonJS form `var <Local> = require("<module>");` inside ESM output.
	let Local = if let Some(Rest) = Line.strip_prefix("import ") {
		Rest.split_whitespace().next()?.to_string()
	} else if let Some(Rest) = Line
		.strip_prefix("var ")
		.or_else(|| Line.strip_prefix("const "))
		.or_else(|| Line.strip_prefix("let "))
	{
		let mut Parts = Rest.splitn(2, '=');

		let Local = Parts.next()?.trim();

		if !Parts.next()?.trim().starts_with("require(") {
			return None;
		}

		Local.to_string()
	} else {
		return None;
	};

	for Name in Names {
		let mut Quoted = Hosted::Text::Builder::New();

		Quoted.Char('"').Text(&Emitted(Name)).Char('"');

		if Line.contains(&Quoted.Finish()) {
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

	// The compiled helper may end with a trailing `export { _name as default
	// };` (esbuild shape), so the export is cut where it starts rather than
	// assumed to be a prefix. Inlining two helpers into one module would
	// otherwise declare `default` twice.
	let Body = match Source.find("\nexport {") {
		Some(Index) => Source[..Index].to_string(),

		None => Source.to_string(),
	};

	// OXC's transpile keeps the helper's doc comment and writes
	// `export default function _<Name>` (no trailing export block), so the
	// export keyword is dropped wherever it sits, not only at the start.
	let Body = match Body.find("export default ") {
		Some(Index) => {
			let mut Out = Hosted::Text::Builder::New();

			Out.Text(&Body[..Index])
				.Text(&Body[Index + "export default ".len()..]);

			Out.Finish()
		},

		None => Body,
	};

	// The emitter names the local after the helper, but the definition is
	// renamed to whatever the import asked for rather than assuming it.
	let mut Canonical = Hosted::Text::Builder::New();

	Canonical.Text("function _").Text(Name);

	let Canonical = Canonical.Finish();

	// `Canonical` ends at the name; the rest of the body starts at the
	// parameter list, so the slice begins exactly there.
	match Body.find(&Canonical) {
		Some(Index) => {
			let mut Out = Hosted::Text::Builder::New();

			Out.Text(&Body[..Index])
				.Text("function ")
				.Text(&Local)
				.Text(&Body[Index + Canonical.len()..]);

			Out.Finish()
		},

		None => Body,
	}
}

/// The helper sources, in the order of `Names`.
///
/// Each is compiled from the typed `.ts` beside this module by the build
/// script, so what is carried here is JavaScript rather than source with
/// annotations. The build writes them under `OUT_DIR/Inline/Runtime`, which is
/// the module's own address.
const Sources:[&str; 4] = [
	include_str!(concat!(env!("OUT_DIR"), "/Inline/Runtime/decorate.js")),
	include_str!(concat!(env!("OUT_DIR"), "/Inline/Runtime/decorateParam.js")),
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Inline/Runtime/decorateMetadata.js"
	)),
	include_str!(concat!(env!("OUT_DIR"), "/Inline/Runtime/usingCtx.js")),
];
