//! # Fact::Scan::History::Changes: ids added and removed per revision
//!
//! ## Contract
//!
//! - `Fn(&[Receipt::Struct]) -> Vec<Change::Struct>`: per revision (oldest
//!   first) the ids added and removed relative to the previous revision; the
//!   first revision lists every id as added.
//! - `MUST` sort the receipts by `Date` before folding (mechanism: `sort_by`).
//!
//! ## Limits
//!
//! - Compares one revision with its immediate predecessor only; an id that
//!   disappeared and returned reads as removed then added.
//! - Orders by the author date string, not the commit graph.

/// Per revision the ids added and removed relative to the previous (older)
/// revision, oldest-first.
pub fn Fn(
	Receipts:&[super::super::Contract::Receipt::Struct],
) -> Vec<super::super::Contract::Change::Struct> {

	let mut Order:Vec<&super::super::Contract::Receipt::Struct> =
		Receipts.iter().collect();

	Order.sort_by(|Left, Right| Left.Date.cmp(&Right.Date));

	let mut Out:Vec<super::super::Contract::Change::Struct> = Vec::new();

	let mut Previous:Option<&super::super::Contract::Receipt::Struct> = None;

	for Each in Order {
		let (Added, Removed) = match Previous {
			None => (Each.IDs.clone(), Vec::new()),

			Some(Before) => {
				(
					{
						let Eliminated:Vec<String> = Each
							.IDs
							.iter()
							.filter(|ID| !Before.IDs.contains(ID))
							.cloned()
							.collect();

						Eliminated
					},

					{
						let Eliminated:Vec<String> = Before
							.IDs
							.iter()
							.filter(|ID| !Each.IDs.contains(ID))
							.cloned()
							.collect();

						Eliminated
					},
				)
			},
		};

		Out.push(super::super::Contract::Change::Struct {
			Rev:Each.Rev.clone(),

			Date:Each.Date.clone(),

			Added,

			Removed,
		});

		Previous = Some(Each);
	}

	Out
}
