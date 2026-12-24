//! # Inline::Runtime::Helper::Definition: one helper under the local name
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Local>) -> String`: the definition of one helper, under the
//!   local name the emitter chose, with its export cut.
//!
//! ## Limits
//!
//! - An unknown helper name yields an empty string.

/// The definition of one helper, under the local name the emitter chose.
pub(crate) fn Fn(Name:&str, Local:String) -> String {
	let Source = match Names::Const.iter().position(|Each| *Each == Name) {
		Some(Index) => Sources::Const[Index],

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
			let mut Out = Hosted::Text::Builder::Struct::New();

			Out.Text(&Body[..Index])
				.Text(&Body[Index + "export default ".len()..]);

			Out.Finish()
		},

		None => Body,
	};

	// The emitter names the local after the helper, but the definition is
	// renamed to whatever the import asked for rather than assuming it.
	let mut Canonical = Hosted::Text::Builder::Struct::New();

	Canonical.Text("function _").Text(Name);

	let Canonical = Canonical.Finish();

	// `Canonical` ends at the name; the rest of the body starts at the
	// parameter list, so the slice begins exactly there.
	match Body.find(&Canonical) {
		Some(Index) => {
			let mut Out = Hosted::Text::Builder::Struct::New();

			Out.Text(&Body[..Index])
				.Text("function ")
				.Text(&Local)
				.Text(&Body[Index + Canonical.len()..]);

			Out.Finish()
		},

		None => Body,
	}
}

use super::super::Contract::Names;
use super::super::Contract::Sources;
