//! # Test::Exclude::Pattern: exclusion pattern tests: wildcard segments, literal boundaries, subtrees and `**` spans

#[path = "Pattern/DoubleStarSpansSegments.rs"]
pub mod DoubleStarSpansSegments;

#[path = "Pattern/LiteralPatternKeepsItsBoundary.rs"]
pub mod LiteralPatternKeepsItsBoundary;

#[path = "Pattern/TrailingStarIsASubtree.rs"]
pub mod TrailingStarIsASubtree;

#[path = "Pattern/WildcardSegmentMatchesWithinOneSegment.rs"]
pub mod WildcardSegmentMatchesWithinOneSegment;
