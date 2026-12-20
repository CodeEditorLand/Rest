//! # CLI::Sequential: the walk built in order
//!
//! ## Contract
//!
//! - `Fn(Entry: Entry::Struct)`: selects entries whose whole last component
//!   equals `Pattern`, strips the last component, awaits one `Build::Fn` future
//!   per entry through `join_all`, and passes successful results to
//!   `Summary::Fn`.
//! - Refuses an entry that matches only by prefix: the comparison is equality
//!   on the whole last component (mechanism: `*Last == Entry.Pattern`).
//! - `MUST` end in `CLI::Summary::Fn` (mechanism: single call site).
//!
//! ## Limits
//!
//! - Build failures become `Err(String)` values that are discarded by
//!   `filter_map(|Each| Each.ok())` and never printed.
//! - `join_all` polls the build futures concurrently; `Build::Fn` is currently
//!   a no-op returning an empty map.

use crate::{
	Build,
	CLI::{Entry, Summary},
};

/// Build every entry whose last component matches the pattern, in order.
pub async fn Fn(Entry:Entry::Struct) {

	let Separator = Entry.Separator.to_string();

	Summary::Fn(
		futures::future::join_all(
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
												One[0..Length - 1]
													.join(&Separator),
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
		.await
		.into_iter()
		.filter_map(|Each| Each.ok())
		.collect::<Vec<_>>(),
	);
}
