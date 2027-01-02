//! # Fact::Upstream::Contribution::Projection::Test::Support::Sample_Routes: sample routes

pub fn Fn() -> Vec<Row::Route_Row::Struct> {
	vec![Row::Route_Row::Struct {
		Command: String::from("publisher.sample.run"),

		Handler: String::from("RunSample"),

		Owner: String::from("Mountain"),

		Capability: String::new(),

		State: String::from("Routed"),
	}]
}

use super::super::super::Row;
