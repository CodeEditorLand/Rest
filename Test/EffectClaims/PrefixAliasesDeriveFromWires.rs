//! # Test::EffectClaims::PrefixAliasesDeriveFromWires: domain-prefix compatibility is derived from the channel wire vocabulary; no hand alias table exists, and unrelated prefixes/suffixes stay false

/// Domain-prefix compatibility is derived from the channel wire vocabulary;
/// no hand alias table exists, and unrelated prefixes/suffixes stay false.
#[test]
pub fn Fn() {
	let mut Wires: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Wire in [
		"probe:read",
		"auth:getsession",
		"commands:run",
		"file:stat",
		"tasks:run",
		"workspaces:list",
	] {
		Wires.insert(Normalise::Fn(Wire));
	}

	for Claim in [
		"Probe.Read",
		"authentication:getSession",
		"command:run",
		"filesystem:stat",
		"task:run",
		"workspace:list",
	] {
		assert!(
			Resolves::Fn(&Wires, &Normalise::Fn(Claim)),
			"{Claim} resolves through the wire vocabulary"
		);
	}

	for Claim in [
		"other:run",
		"command:other",
		"com:run",
		"file:read",
		"authentication:other",
	] {
		assert!(
			!Resolves::Fn(&Wires, &Normalise::Fn(Claim)),
			"{Claim} must not resolve through an unrelated prefix or suffix"
		);
	}
}

use LibraryRest::Fact::Upstream::EffectClaims::Contract::{
	Normalise,
	Resolves,
};
