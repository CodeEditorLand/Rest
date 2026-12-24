//! # Reach::Explore::Classify::Topic_Seed: the seed module of one topic

use super::Topics::Const as Topics;

/// The seed module of one topic, by name.
pub fn Fn(Name:&str) -> Option<&'static str> {
	Topics
		.iter()
		.find(|(Topic, _)| *Topic == Name)
		.map(|(_, Seed)| *Seed)
}
