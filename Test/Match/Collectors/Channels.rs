//! # Test::Match::Collectors::Channels: channel collector tests: generic matcher, local constants, handlers, object constants and enum members

#[path = "Channels/ChannelsCollectorIsTheGenericMatcher.rs"]
pub mod ChannelsCollectorIsTheGenericMatcher;

#[path = "Channels/ChannelsCollectorResolvesAFileLocalConstChannelID.rs"]
pub mod ChannelsCollectorResolvesAFileLocalConstChannelID;

#[path = "Channels/ChannelsCollectorResolvesAHandlerIdentifierToItsInitializer.rs"]
pub mod ChannelsCollectorResolvesAHandlerIdentifierToItsInitializer;

#[path = "Channels/ChannelsCollectorResolvesALocalObjectConstChannelID.rs"]
pub mod ChannelsCollectorResolvesALocalObjectConstChannelID;

#[path = "Channels/ChannelsCollectorResolvesAnEnumMemberChannelIDThroughTheTable.rs"]
pub mod ChannelsCollectorResolvesAnEnumMemberChannelIDThroughTheTable;
