//! # Test::Match::Collectors::Channels::ChannelsCollectorResolvesALocalObjectConstChannelID: a member of a local string-literal object const resolves to its value

/// A member of a local string-literal object const resolves to its value.
#[test]
pub fn Fn() {
	let Source = "const ChannelIDs = { AgentHost: 'agentHost', Logger: \
	              'logger' };\nserver.registerChannel(ChannelIDs.AgentHost, \
	              handler);";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let Rows = LibraryRest::Fact::Declaration::Channels::From::Fn(
		Source,
		&Parsed.program,
	);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(
		Rows[0].ID, "agentHost",
		"a member of a local string-literal object const resolves to its value"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
