//! # Fact::Scan::History::Timeline: first and last sighting per id
//!
//! ## Contract
//!
//! - `Fn(&[Receipt::ContractReceipt]) ->
//!   Vec<TimelineRow::ContractTimelineRow>`: per `kind|id` key, the newest
//!   (`First_Rev`/`First_Date`) and oldest (`Last_Rev`/`Last_Date`) revision
//!   that carried it, ordered oldest-first by date.
//! - `MUST` sort the receipts by `Date` before folding (mechanism: `sort_by`).
//!
//! ## Limits
//!
//! - Orders by the author date string, not the commit graph.
//! - A key absent for a revision is invisible: gaps are not recorded.

/// Per `kind|id` first/last seen revision and date, oldest-first.
pub fn Fn(
	Receipts: &[super::super::Contract::Receipt::ContractReceipt],
) -> Vec<super::super::Contract::TimelineRow::ContractTimelineRow> {
	let mut Order: Vec<&super::super::Contract::Receipt::ContractReceipt> =
		Receipts.iter().collect();

	Order.sort_by(|Left, Right| Left.Date.cmp(&Right.Date));

	let mut Seen: BBTreeMap<
		String,
		super::super::Contract::TimelineRow::ContractTimelineRow,
	> = BBTreeMap::new();

	for Each in &Order {
		for ID in &Each.IDs {
			let Kind = ID.split('|').next().unwrap_or("").to_string();

			Seen.entry(ID.clone())
				.and_modify(|Row| {
					Row.Last_Rev = Each.Rev.clone();

					Row.Last_Date = Each.Date.clone();
				})
				.or_insert_with(|| {
					super::super::Contract::TimelineRow::ContractTimelineRow {
						Kind,

						ID: ID.clone(),

						First_Rev: Each.Rev.clone(),

						First_Date: Each.Date.clone(),

						Last_Rev: Each.Rev.clone(),

						Last_Date: Each.Date.clone(),
					}
				});
		}
	}

	Seen.into_values().collect()
}

use bbtree::unsync::BBTreeMap;
