//! # Exclude::Pattern::Segment: one segment with `*` inside it
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> bool`: whether one segment matches one pattern segment,
//!   with `*` inside it.
//!
//! ## Limits
//!
//! - Every character other than `*` is literal.

/// Whether one segment matches one pattern segment, with `*` inside it.
pub(super) fn Fn(Name:&str, Pattern:&str) -> bool {

	let Name:Vec<char> = Name.chars().collect();

	let Pattern:Vec<char> = Pattern.chars().collect();

	let mut At = 0usize;

	let mut Want = 0usize;

	let mut Star:Option<usize> = None;

	let mut Resume = 0usize;

	while At < Name.len() {
		match Pattern.get(Want) {
			Some('*') => {
				Star = Some(Want);

				Resume = At;

				Want += 1;
			},

			Some(Each) => {
				match *Each == Name[At] {
					true => {
						At += 1;

						Want += 1;
					},

					false => {
						match Star {
							Some(Back) => {
								Want = Back + 1;

								Resume += 1;

								At = Resume;
							},

							None => {
								return false;
							},
						}
					},
				}
			},

			None => {
				match Star {
					Some(Back) => {
						Want = Back + 1;

						Resume += 1;

						At = Resume;
					},

					None => {
						return false;
					},
				}
			},
		}
	}

	while Pattern.get(Want) == Some(&'*') {
		Want += 1;
	}

	Want == Pattern.len()
}
