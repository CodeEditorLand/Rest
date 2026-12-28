//! # Fact::Upstream::EffectClaims::Function: one named function in a parsed file
//!
//! ## Contract
//!
//! - `Fn(&File, <Name>) -> Option<&ItemFn>`: the first top-level function whose
//!   identifier is `<Name>`.
//! - Refuses a file without such a function with `None` (mechanism: loop
//!   fallthrough).
//!
//! ## Limits
//!
//! - Reads top-level items only; a method inside an impl block is not found.
//! - The first match wins when two functions share the name.

/// One named function in a file.
pub fn Fn<'a>(Source:&'a File, Name:&str) -> Option<&'a syn::ItemFn> {

	for Each in &Source.items {
		if let syn::Item::Fn(Value) = Each {
			if Value.sig.ident == Name {
				return Some(Value);
			}
		}
	}

	None
}

use syn::File;
