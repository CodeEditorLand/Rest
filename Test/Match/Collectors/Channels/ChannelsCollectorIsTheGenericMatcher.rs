//! # Test::Match::Collectors::Channels::ChannelsCollectorIsTheGenericMatcher: the `Channels` collector reads the channel id, the service heuristic and the target text

/// The `Channels` collector reads the channel id, the service heuristic and
/// the target text.
#[test]
pub fn Fn() {
	let Source = "server.registerChannel('mainThreadFiles', (ctx) => new \
	              FileChannel(ctx, IFileService));";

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

	assert_eq!(Rows[0].ID, "mainThreadFiles");

	assert_eq!(Rows[0].Service, "IFileService", "service heuristic survives");

	assert!(Rows[0].Target.contains("FileChannel"), "target text survives");
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
