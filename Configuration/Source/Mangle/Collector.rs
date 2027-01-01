//! # Mangle::Collector: collect every distinct `#private` name in declaration order

/// The private-identifier visitor.
pub mod ImplVisit;

/// Collect every distinct `#private` name in declaration order.
pub(super) struct MangleCollectorRow<'a> {
	pub(super) Names: Vec<String>,

	pub(super) _Mark: std::marker::PhantomData<&'a ()>,
}
