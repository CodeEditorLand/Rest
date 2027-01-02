//! # Test::Match::Collectors::Channels::ChannelsCollectorResolvesAHandlerIdentifierToItsInitializer: a bare identifier handler resolves to its initializer for target text and service interface

/// A bare identifier handler resolves to its initializer for target text and
/// service interface.
#[test]
pub fn Fn() {
	let Source = "const encryptionChannel = \
	              ProxyChannel.fromService(accessor.\
	              get(IEncryptionMainService), \
	              disposables);\nserver.registerChannel('encryption', \
	              encryptionChannel);";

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

	assert_eq!(Rows[0].ID, "encryption");

	assert!(
		Rows[0].Target.contains("ProxyChannel.fromService"),
		"the bare identifier handler resolves to its initializer, got: {}",
		Rows[0].Target
	);

	assert_eq!(
		Rows[0].Service, "IEncryptionMainService",
		"the service interface is read from the resolved initializer"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
