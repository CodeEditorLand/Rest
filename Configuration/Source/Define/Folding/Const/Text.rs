//! # Define::Folding::Const::Text: the JavaScript literal text for the value

impl Const {
	/// The JavaScript literal text for the value.
	pub(in crate::Define) fn Text(&self) -> String {
		match self {
			Self::Bool(Each) => Each.to_string(),

			Self::Number(Each) => {
				if Each.is_nan() {
					String::from("NaN")
				} else if Each.is_infinite() {
					match Each.is_sign_negative() {
						true => String::from("-Infinity"),

						false => String::from("Infinity"),
					}
				} else if *Each == 0.0 {
					match Each.is_sign_negative() {
						true => String::from("-0"),

						false => String::from("0"),
					}
				} else {
					match Each.fract() == 0.0 && Each.abs() < 1e15 {
						true => format!("{}", *Each as i64),

						false => Each.to_string(),
					}
				}
			},

			Self::Text(Each) => {
				let mut Codegen = oxc_codegen::Codegen::new();

				Codegen.print_string(Each);

				Codegen.into_source_text()
			},

			Self::Null => String::from("null"),

			Self::Undefined => String::from("undefined"),
		}
	}
}

use super::Enum as Const;
