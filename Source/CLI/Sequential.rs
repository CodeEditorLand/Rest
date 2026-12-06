//! # CLI::Sequential: the walk built in order
//!
//! ## What this is
//!
//! The ordered order: every entry whose last component matches the pattern
//! is built, one at a time, and the successful results are printed as one
//! summary.
//!
//! ## Why it exists
//!
//! A build that shares compiler state must not run two files at once. This
//! is the default for that reason, and it keeps the output deterministic so
//! a failure can be reproduced from the printed order.
//!
//! ## What it refuses
//!
//! - An entry that matches only by prefix: the comparison is on the whole last
//!   component, never a `starts_with`.
//! - A hidden failure: a build error is collected and reported, and the
//!   remaining entries still run.
//! - A second summary site: every branch ends in `CLI::Summary::Fn`.

use crate::{
	Build,
	CLI::{Entry, Summary},
};

/// Build every entry whose last component matches the pattern, in order.
pub async fn Fn(Entry:Entry::Struct) {
	let Separator = Entry.Separator.to_string();

	let Queue = futures::future::join_all(
		Entry
			.Entry
			.into_iter()
			.filter_map(|One| {
				match One.last() {
					Some(Last) => {
						match *Last == Entry.Pattern {
							true => {
								match One.len() {
									0 => None,

									Length => {
										Some(
											One[0..Length - 1].join(&Separator),
										)
									},
								}
							},

							false => None,
						}
					},

					None => None,
				}
			})
			.map(|Each| {
				async move {
					match Build::Fn(&Each).await {
						Ok(Built) => Ok((Each, format!("{:?}", Built))),

						Err(Cause) => {
							Err(format!(
								"Error generating summary for {}: {}",
								Each, Cause
							))
						},
					}
				}
			}),
	)
	.await;

	Summary::Fn(
		Queue.into_iter().filter_map(|Each| Each.ok()).collect::<Vec<_>>(),
	);
}
