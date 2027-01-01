//! # Mangle::Short: one candidate short name for an index

/// One candidate short name for the index `N`: `a`..`z`, `A`..`Z`, then
/// `a0`..`a9`, `aa`.. skipping reserved words.
pub(super) fn Fn(mut N: usize) -> String {
	const Letters: &[u8] =
		b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

	loop {
		let Base = Letters.len();

		let mut Name = String::new();

		let mut Left = N;

		loop {
			Name.insert(0, Letters[Left % Base] as char);

			Left /= Base;

			if Left == 0 {
				break;
			}

			Left -= 1;
		}

		if !Reserved.contains(&Name.as_str()) {
			return Name;
		}

		N += 1;
	}
}

use super::Reserved::Const as Reserved;
