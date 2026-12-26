//! # NLS::Replace: inline the translations a source asks for
//!
//! ## Contract
//!
//! - `Rewrite::Fn(Source: &str, Bundle: &BBTreeMap<String, String>) -> String`:
//!   parses `<Source>` as TypeScript and rewrites every `localize`/`localize2`
//!   call (bare or `nls.`) whose key is a string literal or an info object with
//!   a string-literal `key` property and whose key is in `<Bundle>`:
//!   - `localize` becomes the translated value;
//!   - `localize2` becomes `{ value: ..., original: ... }`, where `value` is
//!     the translated value and `original` is the call's default message;
//!   - trailing arguments format `{n}` placeholders the way `vs/nls`'s
//!     `_format` does: literal arguments (string, numeric, boolean, `null`,
//!     `undefined`) are formatted at build time, and a call with any other
//!     trailing argument is rewritten to a self-contained inline formatter that
//!     evaluates the arguments once at run time. `localize2` formats both
//!     `value` and `original` with the same arguments.
//! - `MUST` escape backslashes, single quotes and line terminators in a stored
//!   value, the original message and every formatted string so the emitted
//!   single-quoted literal parses (mechanism: `Escape`).
//! - Refuses a missing key as an empty string: returns the original match
//!   (mechanism: `match` on `Bundle.get`).
//! - Refuses a call that has a second argument which is not a string literal,
//!   and a `localize2` call without a string-literal default message, by
//!   leaving the call unchanged (mechanism: `match` on
//!   `Argument::StringLiteral`).
//! - `MUST` apply the replacements from the end of the source so earlier byte
//!   spans keep their offsets (mechanism: reverse-ordered `replace_range`).
//!
//! ## Limits
//!
//! - Parses `<Source>` as TypeScript and ignores parse diagnostics; it does not
//!   resolve keys built at run time or calls whose key or message is not a
//!   literal.
//! - A nested `localize`/`localize2` call in a trailing argument of a replaced
//!   call is rewritten recursively before the argument text is embedded in the
//!   outer replacement.
//! - Does not reproduce the pseudo-localization arm of `_format` at run time:
//!   an inlined literal is emitted as written. `Format::Pseudo::Fn` is the pure
//!   `_format` pseudo transform for callers that know the active language is
//!   pseudo (double lowercase `aouei`, wrap in fullwidth brackets); the runtime
//!   language check remains the loader's.
//! - Does not update source maps.
//! - A numeric literal argument whose magnitude JavaScript renders in exponent
//!   notation (`abs < 1e-6` or `abs >= 1e21`) is formatted at build time in
//!   JavaScript's exponent form (`1e+21`, `1e-7`) by `Format::Number_Text`.
//!
//! Because: an inlined build ships the strings instead of the loader, and an
//! unknown key must stay exactly as written; trailing arguments still need
//! `_format`'s placeholder substitution, and `localize2` returns the
//! `{ value, original }` shape the runtime expects, so replacing it with a bare
//! string would change its type.

pub mod Contract;

pub mod Format;

pub mod Rewrite;

#[cfg(test)]
mod Tests;
