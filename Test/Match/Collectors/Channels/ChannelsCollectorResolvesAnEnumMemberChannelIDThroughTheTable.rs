//! # Test::Match::Collectors::Channels::ChannelsCollectorResolvesAnEnumMemberChannelIDThroughTheTable: a cross-file enum member channel id resolves through the enum table

/// A cross-file enum member channel id resolves through the enum table.
#[test]
pub fn Fn() {
	let Source =
		"server.registerChannel(AgentHostIPCChannels.Logger, loggerChannel);";

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Source,
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	let mut Enums: bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	Enums.insert(
		String::from("AgentHostIPCChannels.Logger"),
		String::from("logger"),
	);

	let Rows = LibraryRest::Fact::Declaration::Channels::From_With::Fn(
		Source,
		&Parsed.program,
		&LibraryRest::Fact::Analysis::Kinds::Defaults::Fn(),
		&Enums,
	);

	assert_eq!(Rows.len(), 1, "one channel row");

	assert_eq!(
		Rows[0].ID, "logger",
		"a cross-file enum member channel id resolves through the enum table"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
