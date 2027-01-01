//! # Reach::Support::Collector: collects import specifiers from anywhere in a module

/// Collects import specifiers from anywhere in a module.
pub(in crate::Reach) struct SupportCollectorRow {
	pub(in crate::Reach) Out: Vec<String>,
}

pub mod ImplVisit;
