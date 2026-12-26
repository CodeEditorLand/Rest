//! # Strip::JSON

/// A JavaScript string literal for one stylesheet.
pub(crate) fn Fn(Text:&str) -> String {

	let mut Out = String::with_capacity(Text.len() + 2);

	Out.push('"');

	for Each in Text.chars() {
		let Code = Each as u32;

		match Code {
			34 => {
				Out.push('\\');

				Out.push('"');
			},

			92 => {
				Out.push('\\');

				Out.push('\\');
			},

			10 => {
				Out.push('\\');

				Out.push('n');
			},

			13 => {
				Out.push('\\');

				Out.push('r');
			},

			9 => {
				Out.push('\\');

				Out.push('t');
			},

			_ => Out.push(Each),
		}
	}

	Out.push('"');

	Out
}

use oxc_allocator::Allocator;

use oxc_ast::ast::Statement;

use crate::Patch;
