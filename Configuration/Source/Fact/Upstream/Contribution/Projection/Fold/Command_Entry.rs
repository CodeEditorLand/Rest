//! # Fact::Upstream::Contribution::Projection::Fold::Command_Entry: one command row keyed by id
//!
//! ## Contract
//!
//! - `Fn(&mut BBTreeMap<String, Row::Command::Struct>, &str) -> &mut
//!   Row::Command::Struct`: returns the row for the id, inserting a default row
//!   with that id when absent.
//!
//! ## Limits
//!
//! - One entry per exact id; no case or whitespace folding.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn<'A>(
	Commands: &'A mut BBTreeMap<String, Row::Command::Struct>,

	ID: &str,
) -> &'A mut Row::Command::Struct {
	Commands.entry(ID.to_string()).or_insert_with(|| {
		Row::Command::Struct {
			ID: ID.to_string(),
			..Row::Command::Struct::default()
		}
	})
}

use bbtree::unsync::BBTreeMap;

use super::super::Row;
