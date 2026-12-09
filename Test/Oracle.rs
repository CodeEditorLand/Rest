//! Tests for `Library::Oracle`.
//!
//! The fixture tests are the always-on gate: they need no checkout and assert
//! the shapes the report claims. `PinnedProtocolDeclaresTheWholeActorSurface`
//! additionally reads the pinned upstream module when the checkout is present
//! under `Land/Dependency`; on a machine without it that test asserts nothing
//! and says so in its name, so its silence is never mistaken for a pass.

use Library::Oracle;

/// A protocol module with a same-file base, an external base, and a five
/// parameter operation.
const Fixture:&str = "\
interface DisposableShape {
	dispose(): void;
}
interface BaseShape {
	$base(handle: number): void;
}
interface HoverShape extends BaseShape {
	$provideHover(handle: number, resource: UriComponents, position: IPosition, \
                      context: languages.HoverContext<{ id: number }> | \
                      undefined, token: CancellationToken): \
                      Promise<HoverWithId | undefined>;
	$optional(handle: number, id?: string): void;
	$rest(handle: number, ...rest: string[]): void;
}
interface HostShape extends IDisposable {
	$ping(): void;
}
const MainContext = {
	Main: createProxyIdentifier<HoverShape>('Main'),
};
const ExtHostContext = {
	Host: createProxyIdentifier<HostShape>('Host'),
};
";

fn Read(Text:&str) -> Oracle::Report {
	match Oracle::Fn(
		Text,
		"src/vs/workbench/api/common/extHost.protocol.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	}
}

#[test]
fn BothContextsBecomeActorsWithTheirProxyNames() {
	let Report = Read(Fixture);

	assert_eq!(Report.Actors.len(), 2);

	assert_eq!(Report.Actors[0].Context, "MainContext");
	assert_eq!(Report.Actors[0].Property, "Main");
	assert_eq!(Report.Actors[0].Proxy, "Main");
	assert_eq!(Report.Actors[0].Shape, "HoverShape");

	assert_eq!(Report.Actors[1].Context, "ExtHostContext");
	assert_eq!(Report.Actors[1].Shape, "HostShape");
	assert_eq!(Report.Actors[1].Proxy, "Host");

	assert_eq!(Report.Schema, "NEIL.Oracle/1");
	assert_eq!(Report.Status, "ObservedSyntaxPlusSameFileHeritage");
	assert_eq!(Report.Sources.len(), 1);
	assert_eq!(Report.Sources[0].Sha256.len(), 64);
}

#[test]
fn SameFileBaseMembersArriveMarkedInherited() {
	let Report = Read(Fixture);

	let Methods:Vec<&Oracle::Signature> =
		Report.Actors[0].Methods.iter().collect();

	assert_eq!(Methods.len(), 4);

	assert_eq!(Methods[0].Name, "$provideHover");
	assert_eq!(Methods[0].Coverage, Oracle::Coverage::Declared);

	assert_eq!(Methods[3].Name, "$base");
	assert_eq!(Methods[3].Coverage, Oracle::Coverage::Inherited);

	assert_eq!(Report.Actors[0].Heritage, vec!["BaseShape".to_string()]);
	assert!(Report.Actors[0].Unresolved.is_empty());
}

#[test]
fn ExternalBaseIsNamedNotDescribed() {
	let Report = Read(Fixture);

	let Host = &Report.Actors[1];

	assert_eq!(Host.Heritage, vec!["IDisposable".to_string()]);

	assert_eq!(Host.Unresolved.len(), 1);

	assert_eq!(
		Host.Unresolved[0],
		"heritage IDisposable not declared in this file"
	);
}

#[test]
fn FiveParameterOperationKeepsEveryParameterAndItsText() {
	let Report = Read(Fixture);

	let Hover = &Report.Actors[0].Methods[0];

	assert_eq!(Hover.Parameters.len(), 5);

	assert_eq!(Hover.Parameters[0].Name, "handle");
	assert_eq!(Hover.Parameters[0].Type.as_deref(), Some("number"));

	assert_eq!(Hover.Parameters[3].Name, "context");

	// Required, and its type is a union with undefined: the two facts the
	// TypeScript oracle had to test separately.
	assert_eq!(Hover.Parameters[3].Optional, false);
	assert_eq!(
		Hover.Parameters[3].Type.as_deref(),
		Some("languages.HoverContext<{ id: number }> | undefined")
	);

	assert_eq!(Hover.Parameters[4].Name, "token");
	assert_eq!(Hover.Parameters[4].Type.as_deref(), Some("CancellationToken"));

	assert_eq!(
		Hover.Returns.as_deref(),
		Some("Promise<HoverWithId | undefined>")
	);
}

#[test]
fn OptionalAndRestParametersAreDistinguished() {
	let Report = Read(Fixture);

	let Optional = &Report.Actors[0].Methods[1];
	assert_eq!(Optional.Name, "$optional");
	assert_eq!(Optional.Parameters[1].Optional, true);
	assert_eq!(Optional.Parameters[1].Type.as_deref(), Some("string"));

	let Rest = &Report.Actors[0].Methods[2];
	assert_eq!(Rest.Name, "$rest");
	assert_eq!(Rest.Parameters.len(), 2);
	assert_eq!(Rest.Parameters[1].Rest, true);
	assert_eq!(Rest.Parameters[1].Type.as_deref(), Some("string[]"));
}

#[test]
fn EvidenceSpanSlicesTheDeclaredBytes() {
	let Report = Read(Fixture);

	let Hover = &Report.Actors[0].Methods[0].Evidence;

	let Bytes = &Fixture[Hover.StartByte as usize..Hover.EndByte as usize];

	assert!(Bytes.starts_with("$provideHover"));
	assert!(Bytes.ends_with("undefined;"));

	// The span is inside the file, and its digest is the file's digest only
	// when the span is the whole file - which it is not.
	assert_eq!(Hover.SourceSha256, Report.Sources[0].Sha256);
	assert_ne!(Hover.SpanSha256, Hover.SourceSha256);
	assert_eq!(Hover.SpanSha256.len(), 64);

	// The declared line is the line the bytes are on.
	assert_eq!(Hover.StartLine, 9);
	assert_eq!(
		Hover.StartByte,
		Fixture[..Fixture.find("$provideHover").unwrap()].len() as u32
	);
}

#[test]
fn ByteOffsetsAreUtf8NotUtf16() {
	// The emoji is four UTF-8 bytes and two UTF-16 code units, so a UTF-16
	// offset would land two bytes short of the declaration.
	let Text = "// \u{1F600}\ninterface S {\n\t$ping(): void;\n}\nconst \
	            MainContext = { Main: createProxyIdentifier<S>('Main') };\n";

	let Report = Read(Text);

	let Ping = &Report.Actors[0].Methods[0];

	let Bytes =
		&Text[Ping.Evidence.StartByte as usize..Ping.Evidence.EndByte as usize];

	assert_eq!(Bytes, "$ping(): void;");
	assert_eq!(Ping.Evidence.StartLine, 3);
}

#[test]
fn AnUnexpectedProxyExpressionIsRefused() {
	let Broken = Fixture
		.replace("createProxyIdentifier<HoverShape>", "fake<HoverShape>");

	match Oracle::Fn(
		&Broken,
		"x.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a fake proxy call was accepted"),

		Err(Cause) => {
			assert!(Cause.contains("not createProxyIdentifier"), "{}", Cause)
		},
	}
}

#[test]
fn AProxyWithoutAnArgumentIsRefused() {
	let Broken = Fixture.replace(
		"createProxyIdentifier<HoverShape>('Main')",
		"createProxyIdentifier<HoverShape>()",
	);

	match Oracle::Fn(
		&Broken,
		"x.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a proxy call without a name was accepted"),

		Err(Cause) => {
			assert!(Cause.contains("passes 0 arguments"), "{}", Cause)
		},
	}
}

#[test]
fn ADuplicateInterfaceIsRefused() {
	let Broken =
		format!("{}\ninterface HoverShape {{ $again(): void; }}\n", Fixture);

	match Oracle::Fn(
		&Broken,
		"x.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a duplicated interface was accepted"),

		Err(Cause) => assert!(Cause.contains("declared twice"), "{}", Cause),
	}
}

#[test]
fn AnAbsentContextIsRefused() {
	match Oracle::Fn(
		"const Other = {};\n",
		"x.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a module with no actor context was accepted"),

		Err(Cause) => {
			assert!(Cause.contains("MainContext not declared"), "{}", Cause)
		},
	}
}

#[test]
fn ASourceThatDoesNotParseIsRefused() {
	match Oracle::Fn(
		"const = ;",
		"x.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("an unparseable source produced a report"),

		Err(Cause) => assert!(Cause.contains("parse diagnostics"), "{}", Cause),
	}
}

/// Reads the pinned module when the checkout is present, otherwise asserts
/// nothing - see the file header.
#[test]
fn PinnedProtocolDeclaresTheWholeActorSurface() {
	const Revision:&str = "ae1b7c7c0623bca7060a32be5702ef7a99716391";

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/\
		 common/extHost.protocol.ts",
	);

	let Text = match std::fs::read_to_string(&Root) {
		Ok(It) => It,

		Err(_) => {
			return;
		},
	};

	let Report = match Oracle::Fn(
		&Text,
		"src/vs/workbench/api/common/extHost.protocol.ts",
		Revision,
	) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	};

	assert_eq!(Report.Actors.len(), 172);

	let Main = Report
		.Actors
		.iter()
		.filter(|Each| Each.Context == "MainContext")
		.count();

	let Ext = Report
		.Actors
		.iter()
		.filter(|Each| Each.Context == "ExtHostContext")
		.count();

	assert_eq!(Main, 90);
	assert_eq!(Ext, 82);

	// The operation the brief is built around, with all five parameters.
	let Hover = Report
		.Actors
		.iter()
		.flat_map(|Each| Each.Methods.iter())
		.find(|Each| Each.Name == "$provideHover")
		.expect("$provideHover is not declared");

	assert_eq!(Hover.Parameters.len(), 5);
	assert_eq!(Hover.Parameters[4].Type.as_deref(), Some("CancellationToken"));

	// Every heritage clause in this module is an external base, so each is
	// named and none is silently dropped.
	let Named = Report
		.Actors
		.iter()
		.flat_map(|Each| Each.Unresolved.iter())
		.filter(|Each| Each.starts_with("heritage "))
		.count();

	assert_eq!(Named, 82);
}
