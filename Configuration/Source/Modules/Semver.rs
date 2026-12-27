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
//! - `Normalize_Range(<range>) -> String`: trim a range and read an empty one
//!   as unconstrained (`*`).
//! - `Accepts(<range>, <version>) -> bool`: whether a version satisfies a
//!   range, accepting conservatively when the range or version cannot be
//!   interpreted (mechanism: `Satisfies`).
//! - `Exact_Pin(<range>, <version>) -> bool`: whether the range is the exact
//!   installed version, so a prerelease pin such as `0.0.2-205` prefers that
//!   suffix over another with the same numeric core.
//! - `Version_Order(<a>, <b>) -> Ordering`: candidate ordering for placement:
//!   numeric components first, then the prerelease suffix (a release ranks
//!   above the same core with a suffix, numeric identifiers compared
//!   numerically).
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

/// A trimmed range; an empty range is unconstrained.
pub(crate) fn Normalize_Range(Range:&str) -> String {

	let Trimmed = Range.trim();

	match Trimmed.is_empty() {
		true => String::from("*"),

		false => Trimmed.to_string(),
	}
}

/// Whether `Range` accepts the installed `Version`; an unparseable range or
/// an unversioned package is accepted conservatively.
pub(crate) fn Accepts(Range:&str, Version:Option<&str>) -> bool {

	match Version {
		Some(Version) => Satisfies(Range, Version).unwrap_or(true),

		None => true,
	}
}

/// Whether `Range` is the exact installed version `Version` (after trimming
/// a leading `=` or `v`), so a prerelease pin such as `0.0.2-205` prefers
/// `0.0.2-205` over another suffix with the same numeric core.
pub(crate) fn Exact_Pin(Range:&str, Version:&str) -> bool {

	let Range = Range.trim();

	let Range = Range.strip_prefix('=').unwrap_or(Range).trim();

	let Range = Range.strip_prefix('v').unwrap_or(Range);

	Range == Version.trim()
}

/// Order two installed version strings for candidate selection: numeric
/// components first, then a prerelease suffix (a release ranks above the same
/// core with a suffix), comparing suffix identifiers numerically when both
/// are numeric. Unparseable versions fall back to string order.
pub(crate) fn Version_Order(A:&str, B:&str) -> std::cmp::Ordering {

	let Key = |Text:&str| -> Option<(u64, u64, u64, Option<String>)> {
		let Text = Text.trim().trim_start_matches(['v', '=']);

		let Text = Text.split('+').next()?;

		let (Core, Pre) = match Text.split_once('-') {
			Some((Core, Pre)) => (Core, Some(Pre.to_string())),

			None => (Text, None),
		};

		let mut Parts = Core.split('.');

		let Major:u64 = Parts.next()?.parse().ok()?;

		let Minor:u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		let Patch:u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		if Parts.next().is_some() {
			return None;
		}

		Some((Major, Minor, Patch, Pre))
	};

	let (Some(AKey), Some(BKey)) = (Key(A), Key(B)) else {
		return A.cmp(B);
	};

	match (AKey.0, AKey.1, AKey.2).cmp(&(BKey.0, BKey.1, BKey.2)) {
		std::cmp::Ordering::Equal => {},

		Other => return Other,
	}

	match (&AKey.3, &BKey.3) {
		(None, None) => std::cmp::Ordering::Equal,

		(None, Some(_)) => std::cmp::Ordering::Greater,

		(Some(_), None) => std::cmp::Ordering::Less,

		(Some(APre), Some(BPre)) => {
			let mut Ait = APre.split('.');

			let mut Bit = BPre.split('.');

			loop {
				match (Ait.next(), Bit.next()) {
					(None, None) => return std::cmp::Ordering::Equal,

					(None, Some(_)) => return std::cmp::Ordering::Less,

					(Some(_), None) => return std::cmp::Ordering::Greater,

					(Some(APart), Some(BPart)) => {
						let Order = match (
							APart.parse::<u64>(),

							BPart.parse::<u64>(),
						) {
							(Ok(APart), Ok(BPart)) => APart.cmp(&BPart),

							_ => APart.cmp(BPart),
						};

						if Order != std::cmp::Ordering::Equal {
							return Order;
						}
					},
				}
			}
		},
	}
}

/// Parse a concrete host version (`v20.11.1`, `20`, `20.11.1-nightly`).
fn Parse_Host(Text:&str) -> Option<Version> {
	let Parts = Components(Text)?;

	Some(Version {
		Major:Parts.first().copied().flatten()?,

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

		Out.push(Some({
			let Eliminated:u64 = Part.parse().ok()?;

			Eliminated
		}));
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

			Out.push(Prim::Lt(match Major > 0 {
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
			}));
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

				(Op, *Tokens.get(Index)?)
			},

			false => (Op, Version_Text),
		};

		Expand(Op, &Components(Version_Text)?, &mut Prims)?;

		Index += 1;
	}

	Some(Prims)
}

#[cfg(test)]
mod Tests;
