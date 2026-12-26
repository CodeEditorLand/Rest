//! # Fact::Analysis::Mine::Noise: the noise fence of common member names and keywords
//!
//! ## Contract
//!
//! - `Const: &[&str]`: the common JavaScript/TypeScript member names and
//!   keywords every file calls, so they say nothing about a feature's
//!   declaration surface.
//!
//! ## Limits
//!
//! - A fixed list; a new builtin or common member must be added by hand.

/// Common JavaScript/TypeScript member names and keywords: every file calls
/// them, so they say nothing about a feature's declaration surface.
pub(super) const Const:&[&str] = &[
	"add",

	"all",

	"and",

	"any",

	"apply",

	"bind",

	"call",

	"catch",

	"charAt",

	"concat",

	"delete",

	"endsWith",

	"entries",

	"every",

	"exec",

	"fill",

	"filter",

	"find",

	"findIndex",

	"flat",

	"flatMap",

	"forEach",

	"get",

	"has",

	"includes",

	"indexOf",

	"join",

	"keys",

	"lastIndexOf",

	"map",

	"match",

	"not",

	"or",

	"pop",

	"push",

	"reduce",

	"reduceRight",

	"replace",

	"replaceAll",

	"resolve",

	"reverse",

	"reject",

	"shift",

	"slice",

	"some",

	"sort",

	"splice",

	"split",

	"startsWith",

	"substr",

	"substring",

	"then",

	"test",

	"toFixed",

	"toJSON",

	"toLowerCase",

	"toString",

	"toUpperCase",

	"trim",

	"trimEnd",

	"trimStart",

	"unshift",

	"valueOf",

	"values",

	"String",

	"Number",

	"Boolean",

	"Array",

	"Object",

	"Promise",

	"Symbol",

	"Error",

	"Set",

	"Map",

	"JSON",

	"Math",

	"Date",

	"RegExp",

	"parseInt",

	"parseFloat",

	"isNaN",

	"isFinite",

	"require",

	"define",

	"console",

	"window",

	"document",

	"addEventListener",

	"removeEventListener",

	"dispatchEvent",

	"appendChild",

	"removeChild",

	"insertBefore",

	"replaceChild",

	"querySelector",

	"querySelectorAll",

	"getElementById",

	"getElementsByClassName",

	"setAttribute",

	"getAttribute",

	"removeAttribute",

	"createElement",

	"append",

	"prepend",

	"before",

	"after",

	"replaceWith",

	"focus",

	"blur",

	"click",

	"setTimeout",

	"clearTimeout",

	"setInterval",

	"clearInterval",

	"requestAnimationFrame",

	"cancelAnimationFrame",

	"affectsConfiguration",

	"getValue",

	"setValue",

	"updateValue",

	"hasValue",

	"fire",

	"emit",

	"listen",

	"once",

	"off",

	"dispose",

	"add",

	"delete",

	"clear",

	"has",

	"set",

	"get",

	"forEach",

	"entries",

	"keys",

	"values",

	"size",

	"localize",

	"localize2",

	"toggle",

	"register",

	"error",

	"trace",

	"warn",

	"info",

	"debug",

	"publicLog",

	"publicLog2",

	"publicLog3",

	"remove",

	"equals",

	"toAction",

	"action",

	"matches",

	"compare",

	"update",

	"reset",

	"close",

	"open",

	"start",

	"stop",

	"cancel",

	"finish",

	"run",

	"invoke",

	"execute",

	"emit",

	"fire",

	"report",

	"measure",

	"mark",

	"flush",

	"load",

	"save",

	"read",

	"write",

	"parse",

	"format",

	"render",

	"draw",

	"paint",

	"layout",

	"resize",

	"focus",

	"select",

	"contains",

	"openEditor",

	"stringify",

	"object",

	"executeCommand",

	"closest",

	"request",

	"setProperty",

	"getProperty",

	"query",

	"insert",

	"insertBefore",

	"dispose",

	"onDidChange",

	"onDidDispose",

	"create",

	"createHash",

	"createQuickPick",

	"createTerminal",

	"createKey",

	"createModel",

	"createById",

	"createSession",

	"createCommandUri",

	"createFileSystemProviderError",

	"createElement",

	"createTextNode",

	"createDocumentFragment",

	"createEvent",

	"createRange",

	"createComment",

	"createTreeWalker",

	"createNodeIterator",

	"createTouch",

	"createTouchList",

	"createExpression",

	"createNSResolver",
];
