//! # Rewrite::Resource::Icon::ChainFor

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;


/// The chain that rewrites scheme URLs, for one placement.
pub fn Fn(Placement:&Placement) -> String {
	crate::Rewrite::Shapes::Program::Substitute::Icon_Chain_For::Fn(
		Placement.Scheme,
		Placement.Application,
		Placement.Extension,
		Placement.FileScheme,
	)
}
