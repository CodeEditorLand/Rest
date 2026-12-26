//! # Insert::Fingerprint: a stable fingerprint of one payload

/// A stable fingerprint of one payload, so a marker can name what it marks.
pub(super) fn Fn(Payload:&str) -> String {

	let mut Hash:u64 = 0xCBF2_9CE4_8422_2325;

	for Each in Payload.as_bytes() {
		Hash ^= *Each as u64;

		Hash = Hash.wrapping_mul(0x0000_0100_0000_01B3);
	}

	format!("{:016x}", Hash)
}
