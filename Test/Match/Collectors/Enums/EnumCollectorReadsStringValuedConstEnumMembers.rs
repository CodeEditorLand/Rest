//! # Test::Match::Collectors::Enums::EnumCollectorReadsStringValuedConstEnumMembers: string-valued enum members become `Enum.Member` pairs and numeric members are skipped

/// String-valued enum members become `Enum.Member` pairs and numeric members
/// are skipped.
#[test]
pub fn Fn() {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		"export const enum AgentHostIPCChannels { Logger = 'logger', \
		 AgentHost = 'agentHost', Numeric = 1 }",
		SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "fixture must parse");

	assert_eq!(
		LibraryRest::Fact::Member::Enums::From::Fn(&Parsed.program),
		vec![
			(
				String::from("AgentHostIPCChannels.Logger"),
				String::from("logger"),
			),
			(
				String::from("AgentHostIPCChannels.AgentHost"),
				String::from("agentHost"),
			),
		],
		"string-valued enum members become Enum.Member pairs; numeric ones \
		 are skipped"
	);
}

use LibraryRest::Fact::{Analysis::Match, Declaration::Commands};
use oxc_allocator::Allocator;
use oxc_span::SourceType;
