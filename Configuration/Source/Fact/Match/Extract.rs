//! # Fact::Match::Extract: the key, its line and its object properties
//!
//! ## Contract
//!
//! - Declares the extraction leaves: `Index` (the line index of one text),
//!   `Origin` (the `<file>:<line>` origin of a byte offset), `Declaration`
//!   (the variable declaration a top-level statement holds), `Argument`
//!   (`Literal` and `Value` - one call argument as a string), `Properties`
//!   (an argument's object-literal properties) and `Key` (`Fn` the key and
//!   its start, `Identifier` the identifier at the key position).
//! - `MUST` keep the key spelling rules in `Key`: the `index` and
//!   `index.property` argument forms with the `Const` and `Text` value forms.
//! - Refuses a missing argument or unresolvable key with `None` (mechanism:
//!   `Option`/`match`).
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; the child leaves own the line
//!   index, the argument decoding, the property table and the key resolution.
//! - Only static identifier property keys are recognised; computed keys are
//!   skipped.
//!
//! Schema index: `Extract` declares its child modules.
//!
//! Because: one matcher serves every declared `FactKind`, so the differing key
//! spellings live here as leaves rather than as more visitors.

pub mod Argument {
	pub mod Literal;

	pub mod Value;
}

pub mod Declaration;

pub mod Index;

pub mod Key;

pub mod Origin;

pub mod Properties;
