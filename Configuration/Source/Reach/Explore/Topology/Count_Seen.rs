//! # Reach::Explore::Topology::Count_Seen: count the true entries

/// Count the true entries in a reachability vector.
pub(in crate::Reach::Explore) fn Fn(Seen:&[bool]) -> usize {

	Seen.iter().filter(|Each| **Each).count()
}
