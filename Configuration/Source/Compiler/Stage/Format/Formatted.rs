//! # Compiler::Stage::Format::Formatted: format one generated module
//!
//! ## Contract
//!
//! - `Fn(Emit::Struct, &Path) -> anyhow::Result<Emit::Struct>`: formats one
//!   generated module and stamps its provenance.
//! - Refuses a generated module that also requested a source map: the inserted
//!   blank lines and banner shift every mapping, so that pair is refused
//!   rather than written stale.
//!
//! ## Limits
//!
//! - The canonical rules are the same ones `dum Format` applies to authored
//!   TypeScript.

use std::path::Path;

use super::Stamp;
use super::super::super::Output::Emit;

/// Format one generated module and stamp its provenance.
///
/// The canonical rules are the same ones `dum Format` applies to authored
/// TypeScript, so the emitter produces the formatted bytes directly and the
/// generated-file fence skips the module afterwards.
///
/// # Errors
///
/// Returns an error when the generated module also requested a source map:
/// the inserted blank lines and banner shift every mapping, so that pair is
/// refused rather than written stale.
pub(in crate::Compiler) fn Fn(
	mut Emitted:Emit::Struct,
	
	Output:&Path,
) -> anyhow::Result<Emit::Struct> {
	if Emitted.Map.is_some() {
		return Err(anyhow::anyhow!(
			"generated output cannot carry a source map: {}",
			Output.display()
		));
	}

	let Code = Style::LineEnding::Normalise(&Emitted.Code);

	let Code = Style::Blank::TypeScript::Transform::Fn(&Code);

	let Code = Style::Keys::Collect::Transform_TypeScript::Fn(&Code, Output);

	Emitted.Code = Stamp::Fn(Code, "Rest");

	Ok(Emitted)
}
