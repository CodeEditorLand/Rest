//! # Modules::Semver: compare a package version against a range
//!
//! ## Contract
//!
//! - `Satisfies(<Range>, <Version>) -> Option<bool>`: whether `<Version>`
//!   satisfies the npm-style `<Range>`, or `None` when either the version or
//!   the range cannot be interpreted.
//! - `MUST` support the range forms package manifests use for `engines` and
//!   `peerDependencies`: `*`/`x`, exact and partial versions, `=`, `>`, `>=`,
//!   `<`, `<=`, `^`, `~`, hyphen ranges (`a - b`), whitespace-separated
//!   intersections and `||` alternatives.
//! - `MUST` be conservative: an unparseable range or version answers `None`,
//!   never a false mismatch.
//!
//! ## Limits
//!
//! - A prerelease/build suffix on the version is ignored for ordering, and
//!   npm's prerelease opt-in rules are not modelled.
//! - `!=`, `npm:` aliases, tags and workspace/file specs are not ranges and
//!   answer `None`.

/// A parsed three-component version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
	Major:u64,

	Minor:u64,

	Patch:u64,
}

/// One primitive comparison a range expands into.
#[derive(Clone, Copy, Debug)]
enum Prim {
	Ge(Version),

	Gt(Version),

	Le(Version),

	Lt(Version),

	Eq(Version),
}

/// Whether `Version_Text` satisfies `Range`, or `None` when either cannot be
/// interpreted.
pub(in crate::Modules) fn Satisfies(
	Range:&str,

	Version_Text:&str,
) -> Option<bool> {
	let Host = Parse_Host(Version_Text)?;

	let Range = Range.trim();

	if Range.is_empty() {
		return Some(true);
	}

	let mut Seen = false;

	for Text in Range.split("||") {
		let Prims = Alternative(Text)?;

		Seen = true;

		if Prims.iter().all(|Each| Check(*Each, Host)) {
			return Some(true);
		}
	}

	match Seen {
		true => Some(false),

		false => None,
	}
}

/// Parse a concrete host version (`v20.11.1`, `20`, `20.11.1-nightly`).
fn Parse_Host(Text:&str) -> Option<Version> {
	let Parts = Components(Text)?;

	let Major = Parts.first().copied().flatten()?;

	Some(Version {
		Major,

		Minor:Parts.get(1).copied().flatten().unwrap_or(0),

		Patch:Parts.get(2).copied().flatten().unwrap_or(0),
	})
}

/// Split a version or partial version into up to three numeric components,
/// where `None` is a wildcard (`*`, `x`, `X`). A prerelease or build suffix is
/// ignored.
fn Components(Text:&str) -> Option<Vec<Option<u64>>> {
	let Text = Text.trim().trim_start_matches(['v', '=']);

	let Text = Text.split(['-', '+']).next()?;

	if Text.is_empty() {
		return None;
	}

	let mut Out:Vec<Option<u64>> = Vec::new();

	let mut Wild = false;

	for Part in Text.split('.') {
		if Part == "*" || Part.eq_ignore_ascii_case("x") {
			Wild = true;

			Out.push(None);

			continue;
		}

		if Wild {
			return None;
		}

		let Value:u64 = Part.parse().ok()?;

		Out.push(Some(Value));
	}

	if Out.is_empty() || Out.len() > 3 {
		return None;
	}

	Some(Out)
}

/// Whether one primitive comparison accepts the host version.
fn Check(Prim:Prim, Host:Version) -> bool {
	match Prim {
		Prim::Ge(Each) => Host >= Each,

		Prim::Gt(Each) => Host > Each,

		Prim::Le(Each) => Host <= Each,

		Prim::Lt(Each) => Host < Each,

		Prim::Eq(Each) => Host == Each,
	}
}

/// Split a comparator token into its operator and version text.
fn Split_Op(Token:&str) -> (&str, &str) {
	for Op in [">=", "<=", "==", ">", "<", "=", "^", "~"] {
		if let Some(Rest) = Token.strip_prefix(Op) {
			return (Op, Rest);
		}
	}

	("", Token)
}

/// Expand one comparator over a partial version into primitives.
fn Expand(Op:&str, Parts:&[Option<u64>], Out:&mut Vec<Prim>) -> Option<()> {
	let Some(Major) = Parts.first().copied().flatten() else {
		// A bare wildcard matches any version for the operators where that is
		// meaningful; a wildcard with a strict ordering operator is refused.
		return match Op {
			"" | "=" | "==" | ">=" | "<=" | "^" | "~" => Some(()),

			_ => None,
		};
	};

	let Minor = Parts.get(1).copied().flatten();

	let Patch = Parts.get(2).copied().flatten();

	let Base =
		Version { Major, Minor:Minor.unwrap_or(0), Patch:Patch.unwrap_or(0) };

	let Next_Major =
		Version { Major:Major.saturating_add(1), Minor:0, Patch:0 };

	let Next_Minor =
		Version { Major, Minor:Minor.unwrap_or(0).saturating_add(1), Patch:0 };

	let Next_Patch = Version {
		Major,

		Minor:Minor.unwrap_or(0),

		Patch:Patch.unwrap_or(0).saturating_add(1),
	};

	match Op {
		"" | "=" | "==" => {
			match (Minor, Patch) {
				(_, Some(_)) => Out.push(Prim::Eq(Base)),

				(Some(_), None) => {
					Out.push(Prim::Ge(Base));

					Out.push(Prim::Lt(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Ge(Base));

					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		">=" => {
			Out.push(Prim::Ge(Base));
		},

		"<" => {
			Out.push(Prim::Lt(Base));
		},

		">" => {
			match (Minor, Patch) {
				(_, Some(_)) => {
					Out.push(Prim::Gt(Base));
				},

				(Some(_), None) => {
					Out.push(Prim::Ge(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Ge(Next_Major));
				},
			}
		},

		"<=" => {
			match (Minor, Patch) {
				(_, Some(_)) => {
					Out.push(Prim::Le(Base));
				},

				(Some(_), None) => {
					Out.push(Prim::Lt(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		"^" => {
			Out.push(Prim::Ge(Base));

			let Upper = match Major > 0 {
				true => Next_Major,

				false => {
					match (Minor, Patch) {
						(Some(0), Some(_)) => Next_Patch,

						(Some(0), None) => {
							Version { Major:0, Minor:1, Patch:0 }
						},

						(Some(_), _) => Next_Minor,

						(None, _) => Version { Major:1, Minor:0, Patch:0 },
					}
				},
			};

			Out.push(Prim::Lt(Upper));
		},

		"~" => {
			Out.push(Prim::Ge(Base));

			match Minor {
				Some(_) => {
					Out.push(Prim::Lt(Next_Minor));
				},

				None => {
					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		_ => return None,
	}

	Some(())
}

/// Parse one `||` alternative (a whitespace-separated intersection, possibly
/// a hyphen range).
fn Alternative(Text:&str) -> Option<Vec<Prim>> {
	let Tokens:Vec<&str> = Text.split_whitespace().collect();

	let mut Prims:Vec<Prim> = Vec::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		let Token = Tokens[Index];

		if Index + 2 < Tokens.len() && Tokens[Index + 1] == "-" {
			let Lower = Components(Token)?;

			let Upper = Components(Tokens[Index + 2])?;

			Expand(">=", &Lower, &mut Prims)?;

			let Major = Upper.first().copied().flatten()?;

			let Minor = Upper.get(1).copied().flatten();

			let Patch = Upper.get(2).copied().flatten();

			let Base = Version {
				Major,

				Minor:Minor.unwrap_or(0),

				Patch:Patch.unwrap_or(0),
			};

			match (Minor, Patch) {
				(_, Some(_)) => {
					Prims.push(Prim::Le(Base));
				},

				(Some(_), None) => {
					Prims.push(Prim::Lt(Version {
						Major,

						Minor:Minor.unwrap_or(0).saturating_add(1),

						Patch:0,
					}));
				},

				(None, None) => {
					Prims.push(Prim::Lt(Version {
						Major:Major.saturating_add(1),

						Minor:0,

						Patch:0,
					}));
				},
			}

			Index += 3;

			continue;
		}

		let (Op, Version_Text) = Split_Op(Token);

		let (Op, Version_Text) = match Version_Text.is_empty() {
			true => {
				Index += 1;

				let Next = *Tokens.get(Index)?;

				(Op, Next)
			},

			false => (Op, Version_Text),
		};

		let Parts = Components(Version_Text)?;

		Expand(Op, &Parts, &mut Prims)?;

		Index += 1;
	}

	Some(Prims)
}

#[cfg(test)]
mod Tests;
