//! # NLS::Replace::Format::Format_Message: substitute `{n}` placeholders
//!
//! ## Contract
//!
//! - `Fn(<Message>, <Args>) -> String`: the `_format` result for literal
//!   trailing arguments: `{n}` is replaced by the argument at `n`, or
//!   `undefined` when absent.
//!
//! ## Limits
//!
//! - Only `{digits}` placeholders are substituted; any other brace is kept
//!   literally.

/// The `_format` result for literal trailing arguments.
pub(crate) fn Fn(Message: &str, Args: &[String]) -> String {
	if Args.is_empty() {
		return Message.to_string();
	}

	let mut Out = String::new();

	let mut Rest = Message;

	while let Some(Open) = Rest.find('{') {
		let After = &Rest[Open + 1..];

		let Digits =
			After.chars().take_while(|Each| Each.is_ascii_digit()).count();

		let Placeholder =
			Digits > 0 && After.as_bytes().get(Digits) == Some(&b'}');

		if Placeholder {
			Out.push_str(&Rest[..Open]);

			let Index = After[..Digits].parse::<usize>().ok();

			match Index.and_then(|Each| Args.get(Each)) {
				Some(Arg) => Out.push_str(Arg),

				None => Out.push_str("undefined"),
			}

			Rest = &After[Digits + 1..];
		} else {
			Out.push_str(&Rest[..=Open]);

			Rest = &Rest[Open + 1..];
		}
	}

	Out.push_str(Rest);

	Out
}
