//! # Join: two path parts as one path
//!
//! ## Contract
//!
//! - `Join!(<Base>, <Below>) -> String`: joins `<Below>` onto `<Base>` with
//!   `Path::join` and renders the result with `to_string_lossy`.
//! - `MUST` accept a literal, `String` or `&Path` for either part (mechanism:
//!   `AsRef<Path>`).
//! - Refuses a third part: the macro pattern accepts exactly two parts
//!   (mechanism: macro match).
//!
//! ## Limits
//!
//! - The result is lossy: a non-UTF-8 path is replaced by `to_string_lossy`; a
//!   caller with bytes it must not lose passes a `Path` elsewhere.
//! - Does not consult `MAIN_SEPARATOR`; the result is whatever `Path` produces.
//! - Does not accept a longer chain; that composition deserves its own address.
//!
//! Because: `format!("{}/{}", A, B)` cannot know that `A` ends with a
//! separator or that `B` is absolute, while `Path::join` knows both.

/// Two path parts as one path, as text.
#[macro_export]
macro_rules! Join {

	($Base:expr, $Below:expr $(,)?) => {{
		// `AsRef` on both parts, for the same reason `Read!` uses it: a caller
		// passes a literal, a `String` or a `&Path` and should not have to know
		// which reference depth the join wants.
		let BaseValue = $Base;

		let BelowValue = $Below;

		let Base:&::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&BaseValue);

		let Below:&::std::path::Path =
			::std::convert::AsRef::<::std::path::Path>::as_ref(&BelowValue);

		R!(Base.join(Below) |> Lossy)
	}};
}
