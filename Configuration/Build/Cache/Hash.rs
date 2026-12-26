// Build::Cache::Hash: SHA-256 over bytes for content-addressed keys

/// SHA-256 digest of `Bytes` as 64 lower-case hex characters.
pub(super) fn Digest(Bytes:&[u8]) -> String {
	let mut State = State::New();

	State.Update(Bytes);

	Hex(&State.Finish())
}

/// Hex-encode a 32-byte digest as 64 lower-case characters.
fn Hex(Bytes:&[u8; 32]) -> String {
	const DIGITS:&[u8; 16] = b"0123456789abcdef";

	let mut Out = String::with_capacity(64);

	for Byte in Bytes {
		Out.push(DIGITS[((*Byte) >> 4) as usize] as char);

		Out.push(DIGITS[((*Byte) & 0x0F) as usize] as char);
	}

	Out
}

/// SHA-256 round constants: the first 32 bits of the fractional parts of the
/// cube roots of the first 64 primes.
const ROUND:[u32; 64] = [
	0x428A2F98, 0x71374491, 0xB5C0FBCF, 0xE9B5DBA5, 0x3956C25B, 0x59F111F1,
	0x923F82A4, 0xAB1C5ED5, 0xD807AA98, 0x12835B01, 0x243185BE, 0x550C7DC3,
	0x72BE5D74, 0x80DEB1FE, 0x9BDC06A7, 0xC19BF174, 0xE49B69C1, 0xEFBE4786,
	0x0FC19DC6, 0x240CA1CC, 0x2DE92C6F, 0x4A7484AA, 0x5CB0A9DC, 0x76F988DA,
	0x983E5152, 0xA831C66D, 0xB00327C8, 0xBF597FC7, 0xC6E00BF3, 0xD5A79147,
	0x06CA6351, 0x14292967, 0x27B70A85, 0x2E1B2138, 0x4D2C6DFC, 0x53380D13,
	0x650A7354, 0x766A0ABB, 0x81C2C92E, 0x92722C85, 0xA2BFE8A1, 0xA81A664B,
	0xC24B8B70, 0xC76C51A3, 0xD192E819, 0xD6990624, 0xF40E3585, 0x106AA070,
	0x19A4C116, 0x1E376C08, 0x2748774C, 0x34B0BCB5, 0x391C0CB3, 0x4ED8AA4A,
	0x5B9CCA4F, 0x682E6FF3, 0x748F82EE, 0x78A5636F, 0x84C87814, 0x8CC70208,
	0x90BEFFFA, 0xA4506CEB, 0xBEF9A3F7, 0xC67178F2,
];

/// Incremental SHA-256 state.
struct State {
	/// The eight working hash words.
	Hash:[u32; 8],

	/// Partial 64-byte block not yet compressed.
	Buffer:[u8; 64],

	/// Number of valid bytes in `Buffer`.
	Length:usize,

	/// Total message bytes absorbed, for the length padding.
	Total:u64,
}

impl State {
	/// Initial state with the standard SHA-256 hash values.
	fn New() -> Self {
		Self {
			Hash:[
				0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F,
				0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
			],

			Buffer:[0; 64],

			Length:0,

			Total:0,
		}
	}

	/// Absorb bytes, compressing every complete 64-byte block.
	fn Update(&mut self, mut Bytes:&[u8]) {
		self.Total = self.Total.wrapping_add(Bytes.len() as u64);

		if self.Length > 0 {
			let Take = (64 - self.Length).min(Bytes.len());

			self.Buffer[self.Length..self.Length + Take]
				.copy_from_slice(&Bytes[..Take]);

			self.Length += Take;

			Bytes = &Bytes[Take..];

			if self.Length == 64 {
				let Block = self.Buffer;

				self.Compress(&Block);

				self.Length = 0;
			}
		}

		while Bytes.len() >= 64 {
			let mut Block = [0u8; 64];

			Block.copy_from_slice(&Bytes[..64]);

			self.Compress(&Block);

			Bytes = &Bytes[64..];
		}

		if !Bytes.is_empty() {
			self.Buffer[..Bytes.len()].copy_from_slice(Bytes);

			self.Length = Bytes.len();
		}
	}

	/// Pad, compress the final block(s) and return the 32-byte digest.
	fn Finish(mut self) -> [u8; 32] {
		let Bits = self.Total.wrapping_mul(8);

		self.Buffer[self.Length] = 0x80;

		self.Length += 1;

		if self.Length > 56 {
			for Byte in &mut self.Buffer[self.Length..] {
				*Byte = 0;
			}

			let Block = self.Buffer;

			self.Compress(&Block);

			self.Length = 0;
		}

		for Byte in &mut self.Buffer[self.Length..56] {
			*Byte = 0;
		}

		self.Buffer[56..64].copy_from_slice(&Bits.to_be_bytes());

		let Block = self.Buffer;

		self.Compress(&Block);

		let mut Out = [0u8; 32];

		for (Chunk, Word) in Out.chunks_exact_mut(4).zip(self.Hash) {
			Chunk.copy_from_slice(&Word.to_be_bytes());
		}

		Out
	}

	/// Compress one 64-byte block into the hash state.
	fn Compress(&mut self, Block:&[u8; 64]) {
		let mut W = [0u32; 64];

		for (Index, Chunk) in Block.chunks_exact(4).enumerate() {
			W[Index] =
				u32::from_be_bytes([Chunk[0], Chunk[1], Chunk[2], Chunk[3]]);
		}

		for Index in 16..64 {
			let S0 = W[Index - 15].rotate_right(7)
				^ W[Index - 15].rotate_right(18)
				^ (W[Index - 15] >> 3);

			let S1 = W[Index - 2].rotate_right(17)
				^ W[Index - 2].rotate_right(19)
				^ (W[Index - 2] >> 10);

			W[Index] = W[Index - 16]
				.wrapping_add(S0)
				.wrapping_add(W[Index - 7])
				.wrapping_add(S1);
		}

		let [mut A, mut B, mut C, mut D, mut E, mut F, mut G, mut H] =
			self.Hash;

		for Index in 0..64 {
			let S1 =
				E.rotate_right(6) ^ E.rotate_right(11) ^ E.rotate_right(25);

			let Ch = (E & F) ^ ((!E) & G);

			let Temp1 = H
				.wrapping_add(S1)
				.wrapping_add(Ch)
				.wrapping_add(ROUND[Index])
				.wrapping_add(W[Index]);

			let S0 =
				A.rotate_right(2) ^ A.rotate_right(13) ^ A.rotate_right(22);

			let Maj = (A & B) ^ (A & C) ^ (B & C);

			let Temp2 = S0.wrapping_add(Maj);

			H = G;

			G = F;

			F = E;

			E = D.wrapping_add(Temp1);

			D = C;

			C = B;

			B = A;

			A = Temp1.wrapping_add(Temp2);
		}

		self.Hash[0] = self.Hash[0].wrapping_add(A);

		self.Hash[1] = self.Hash[1].wrapping_add(B);

		self.Hash[2] = self.Hash[2].wrapping_add(C);

		self.Hash[3] = self.Hash[3].wrapping_add(D);

		self.Hash[4] = self.Hash[4].wrapping_add(E);

		self.Hash[5] = self.Hash[5].wrapping_add(F);

		self.Hash[6] = self.Hash[6].wrapping_add(G);

		self.Hash[7] = self.Hash[7].wrapping_add(H);
	}
}

#[cfg(test)]
mod Tests {
	include!("Hash/Tests.rs");
}
