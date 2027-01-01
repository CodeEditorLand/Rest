//! # Reach::Explore::Topology::Graph: one import graph over the pinned source

/// One import graph over the pinned source.
pub(in crate::Reach::Explore) struct TopologyGraphRow {
	pub(in crate::Reach::Explore) Files: Vec<String>,

	pub(in crate::Reach::Explore) Index: BBTreeMap<String, usize>,

	pub(in crate::Reach::Explore) Edges: Vec<Vec<usize>>,

	pub(in crate::Reach::Explore) Holes: Vec<[usize; 3]>,

	pub(in crate::Reach::Explore) Closed: usize,

	pub(in crate::Reach::Explore) Open_Inside: BBTreeMap<String, usize>,

	pub(in crate::Reach::Explore) Open_Node: BBTreeMap<String, usize>,

	pub(in crate::Reach::Explore) Open_Pkg: BBTreeMap<String, usize>,
}

use bbtree::unsync::BBTreeMap;
