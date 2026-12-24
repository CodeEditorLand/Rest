//! Parses the schema and protocol sources once.

use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Unified::Struct as Struct;




	/// Parse language features, API methods, `vscode.d.ts` and the protocol
	/// file into one unified document.
	///
	/// # Errors
	///
	/// Returns the first source refusal from `Schema::Parse` or
	/// `Protocol::Parse`.
	pub fn Fn(
		LanguageFeatures:&std::path::Path,

		ExtHost:&std::path::Path,

		VSCodeDts:&std::path::Path,

		ProtocolPath:&std::path::Path,
	) -> Result<Struct, String> {
		let Model = crate::Schema::Parse::Fn_With_API::Fn(
			LanguageFeatures,
			ExtHost,
			VSCodeDts,
		)?;

		let Text = Hosted::File::Read::Fn(ProtocolPath).map_err(|Error| {
			format!("{}: {}", ProtocolPath.display(), Error)
		})?;

		Ok(Struct {
			Model,
			Protocol:crate::Schema::Protocol::Parse::Parse::Fn(&Text, ProtocolPath)?,
		})
	}
