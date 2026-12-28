//! # Modules::Prune: path patterns a placed package never needs at runtime

/// Path patterns a placed package never needs at runtime, with the reason.
pub const Const:&[(&str, &str)] = &[
	("*.map", "source maps are not runtime code"),

	("*.d.ts", "type declarations are compile-time only"),

	(
		"node_modules/",

		"the closure places every dependency itself, hoisted or nested by range",
	),

	("obj/", "native build intermediates"),

	("obj.target/", "native build intermediates"),
];
