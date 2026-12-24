//! # Reducer::Register: bind both ids to this Element's handlers

/// Bind both ids to this Element's handlers.
pub fn Fn() {
	Store::Flow::Reducer::Register::Fn("Rest/Scan", Scan);

	Store::Flow::Reducer::Register::Fn("Rest/Model", Model);
}

use super::Model::Fn as Model;
use super::Scan::Fn as Scan;
