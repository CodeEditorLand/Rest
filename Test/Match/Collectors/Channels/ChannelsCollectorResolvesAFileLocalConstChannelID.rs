//! # Test::Match::Collectors::Channels::ChannelsCollectorResolvesAFileLocalConstChannelID: a channel id held in a file-local const resolves to its string value

/// A channel id held in a file-local const resolves to its string value.
#[test]
pub fn Fn() {
	let Source = "const CHANNEL_ID = \
	              'myChannel';\nserver.registerChannel(CHANNEL_ID, new \
	              MyChannel());";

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
		Rows[0].ID, "myChannel",
		"the identifier channel id resolves through the file-local const"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
