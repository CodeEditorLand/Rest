//! Tests for `Library::Oracle`.
//!
//! The fixture tests are the always-on gate: they need no upstream checkout.
//! `Tree` is exercised against a directory this file owns under
//! `CARGO_TARGET_TMPDIR`, cleared on entry, so a stale file from an earlier run
//! cannot make the skip assertions pass.

use std::path::Path;

use Library::Oracle;

/// A module carrying every declaration kind, one same-file base, two external
/// heritage names, a proxy binding, two imports and two export forms.
/// Deliberately unindented, so an assertion can name a byte offset.
const Fixture:&str = "\
import { Uri } from '../../base/common/uri.js';
import type { IDisposable } from '../../base/common/lifecycle.js';
export interface BaseShape {
dispose(): void;
}
export interface HoverShape extends BaseShape {
$provideHover(handle: number, resource: UriComponents, position: IPosition, \
                      context: languages.HoverContext<{ id: number }> | \
                      undefined, token: CancellationToken): \
                      Promise<HoverWithId | undefined>;
optional?: string;
}
export class Client extends BaseClient implements IDisposable {
channel: string;
constructor() {}
static create(): Client { return new Client(); }
stat(resource: string): Promise<number> { return this.channel.length; }
}
export enum FileType {
Unknown = 0,
File = 1,
}
export type Position = { line: number; character: number };
export const MainContext = {
Main: createProxyIdentifier<HoverShape>('Main'),
};
export { Uri };
export default Client;
";

fn Read(Text:&str) -> Oracle::Report {
	match Oracle::Fn(
		Text,
		"src/protocol.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	}
}

fn Named<'a>(Report:&'a Oracle::Report, Name:&str) -> &'a Oracle::Declaration {
	match Report.Declarations.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not declared", Name),
	}
}

fn Member<'a>(
	Declaration:&'a Oracle::Declaration,
	Name:&str,
) -> &'a Oracle::Member {
	match Declaration.Members.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not a member", Name),
	}
}

#[test]
fn EveryTopLevelDeclarationKindIsReported() {
	let Report = Read(Fixture);

	assert_eq!(Named(&Report, "HoverShape").Kind, Oracle::Kind::Interface);
	assert_eq!(Named(&Report, "BaseShape").Kind, Oracle::Kind::Interface);
	assert_eq!(Named(&Report, "Client").Kind, Oracle::Kind::Class);
	assert_eq!(Named(&Report, "FileType").Kind, Oracle::Kind::Enum);
	assert_eq!(Named(&Report, "Position").Kind, Oracle::Kind::TypeAlias);
	assert_eq!(Named(&Report, "MainContext").Kind, Oracle::Kind::Variable);

	assert_eq!(Report.Schema, "NEIL.Oracle/2");
	assert_eq!(Report.Status, "ObservedSyntaxPlusSameFileHeritage");
	assert_eq!(Report.Language, "typescript");
	assert_eq!(Report.SourceSha256.len(), 64);
}

#[test]
fn SameFileBaseMembersArriveMarkedInherited() {
	let Report = Read(Fixture);

	let Shape = Named(&Report, "HoverShape");

	assert_eq!(Shape.Heritage, vec!["BaseShape".to_string()]);

	assert_eq!(
		Member(Shape, "$provideHover").Coverage,
		Oracle::Coverage::Declared
	);

	assert_eq!(Member(Shape, "optional").Coverage, Oracle::Coverage::Declared);
	assert_eq!(Member(Shape, "dispose").Coverage, Oracle::Coverage::Inherited);

	// The base resolved, so it must not also be reported as an obligation.
	assert!(!Report.Unresolved.iter().any(|Each| Each.contains("BaseShape")));
}

#[test]
fn ExternalHeritageIsNamedNotDescribed() {
	let Report = Read(Fixture);

	let Client = Named(&Report, "Client");

	assert_eq!(
		Client.Heritage,
		vec!["BaseClient".to_string(), "IDisposable".to_string()]
	);

	assert!(Report.Unresolved.contains(
		&"heritage BaseClient not declared in this file".to_string()
	));

	assert!(Report.Unresolved.contains(
		&"heritage IDisposable not declared in this file".to_string()
	));
}

#[test]
fn FiveParameterOperationKeepsEveryParameterAndItsText() {
	let Report = Read(Fixture);

	let Hover = Member(Named(&Report, "HoverShape"), "$provideHover");

	assert_eq!(Hover.Kind, Oracle::MemberKind::Method);
	assert_eq!(Hover.Parameters.len(), 5);

	assert_eq!(Hover.Parameters[0].Name, "handle");
	assert_eq!(Hover.Parameters[0].Type.as_deref(), Some("number"));

	// Required, and its type is a union with undefined: two separate facts.
	assert_eq!(Hover.Parameters[3].Name, "context");
	assert_eq!(Hover.Parameters[3].Optional, false);
	assert_eq!(
		Hover.Parameters[3].Type.as_deref(),
		Some("languages.HoverContext<{ id: number }> | undefined")
	);

	assert_eq!(Hover.Parameters[4].Name, "token");
	assert_eq!(Hover.Parameters[4].Type.as_deref(), Some("CancellationToken"));

	assert_eq!(Hover.Type.as_deref(), Some("Promise<HoverWithId | undefined>"));
}

#[test]
fn OptionalPropertySignatureIsAMemberWithItsType() {
	let Report = Read(Fixture);

	let Optional = Member(Named(&Report, "HoverShape"), "optional");

	assert_eq!(Optional.Kind, Oracle::MemberKind::Property);
	assert_eq!(Optional.Optional, true);
	assert_eq!(Optional.Type.as_deref(), Some("string"));
}

#[test]
fn ClassMembersIncludeConstructorStaticAndProperty() {
	let Report = Read(Fixture);

	let Client = Named(&Report, "Client");

	assert_eq!(
		Member(Client, "constructor").Kind,
		Oracle::MemberKind::Constructor
	);

	assert_eq!(Member(Client, "create").Kind, Oracle::MemberKind::Method);
	assert_eq!(Member(Client, "create").Static, true);
	assert_eq!(Member(Client, "create").Type.as_deref(), Some("Client"));

	assert_eq!(Member(Client, "channel").Kind, Oracle::MemberKind::Property);
	assert_eq!(Member(Client, "channel").Static, false);
	assert_eq!(Member(Client, "channel").Type.as_deref(), Some("string"));

	let Stat = Member(Client, "stat");

	assert_eq!(Stat.Parameters.len(), 1);
	assert_eq!(Stat.Parameters[0].Name, "resource");
	assert_eq!(Stat.Type.as_deref(), Some("Promise<number>"));
}

#[test]
fn EnumMembersCarryTheirInitialisers() {
	let Report = Read(Fixture);

	let Enumeration = Named(&Report, "FileType");

	assert_eq!(Enumeration.Members.len(), 2);

	assert_eq!(
		Member(Enumeration, "Unknown").Kind,
		Oracle::MemberKind::EnumMember
	);

	assert_eq!(Member(Enumeration, "Unknown").Type.as_deref(), Some("0"));
	assert_eq!(Member(Enumeration, "File").Type.as_deref(), Some("1"));
}

#[test]
fn TypeAliasRecordsItsTarget() {
	let Report = Read(Fixture);

	assert_eq!(
		Named(&Report, "Position").Target.as_deref(),
		Some("{ line: number; character: number }")
	);
}

#[test]
fn ProxyBindingCarriesItsContextAndShape() {
	let Report = Read(Fixture);

	assert_eq!(Report.Proxies.len(), 1);

	assert_eq!(Report.Proxies[0].Context, "MainContext");
	assert_eq!(Report.Proxies[0].Property, "Main");
	assert_eq!(Report.Proxies[0].Proxy, "Main");
	assert_eq!(Report.Proxies[0].Shape, "HoverShape");
}

#[test]
fn ImportsRecordSpecifierNamesAndTypeOnly() {
	let Report = Read(Fixture);

	assert_eq!(Report.Imports.len(), 2);

	assert_eq!(Report.Imports[0].Specifier, "../../base/common/uri.js");
	assert_eq!(Report.Imports[0].Names, vec!["Uri".to_string()]);
	assert_eq!(Report.Imports[0].TypeOnly, false);

	assert_eq!(Report.Imports[1].Specifier, "../../base/common/lifecycle.js");
	assert_eq!(Report.Imports[1].Names, vec!["IDisposable".to_string()]);
	assert_eq!(Report.Imports[1].TypeOnly, true);
}

#[test]
fn ExportsRecordNamedAndDefaultForms() {
	let Report = Read(Fixture);

	assert!(Report.Exports.contains(&"Uri".to_string()));
	assert!(Report.Exports.contains(&"default".to_string()));
}

#[test]
fn EvidenceSpanSlicesTheDeclaredBytes() {
	let Report = Read(Fixture);

	let Evidence =
		&Member(Named(&Report, "HoverShape"), "$provideHover").Evidence;

	let Bytes =
		&Fixture[Evidence.StartByte as usize..Evidence.EndByte as usize];

	assert!(Bytes.starts_with("$provideHover("));
	assert!(Bytes.contains(
		"token: CancellationToken): Promise<HoverWithId | undefined>"
	));

	// The span begins where the declaration begins, by byte.
	assert_eq!(
		Evidence.StartByte as usize,
		Fixture.find("$provideHover").expect("the fixture declares it")
	);

	assert_eq!(Evidence.SourceSha256, Report.SourceSha256);
	assert_ne!(Evidence.SpanSha256, Evidence.SourceSha256);
	assert_eq!(Evidence.SpanSha256.len(), 64);
}

#[test]
fn ByteOffsetsAreUtf8NotUtf16() {
	// The emoji is four UTF-8 bytes and two UTF-16 code units, so a UTF-16
	// offset would land two bytes short of the declaration.
	let Text = "// \u{1F600}\ninterface Shape {\n$ping(): void;\n}\n";

	let Report = Read(Text);

	let Ping = Member(Named(&Report, "Shape"), "$ping");

	assert_eq!(
		Ping.Evidence.StartByte as usize,
		Text.find("$ping").expect("the fixture declares it")
	);

	assert_eq!(Ping.Evidence.StartLine, 3);
}

#[test]
fn ASourceThatDoesNotParseIsRefused() {
	match Oracle::Fn(
		"const = ;",
		"broken.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("an unparseable source produced a report"),

		Err(Cause) => assert!(Cause.contains("parse diagnostics"), "{}", Cause),
	}
}

#[test]
fn AnUnsupportedExtensionIsRefusedNotGuessed() {
	match Oracle::Fn("", "view.vue", "0123456789012345678901234567890123456789")
	{
		Ok(_) => panic!("a .vue file was read as TypeScript"),

		Err(Cause) => {
			assert!(Cause.contains("unsupported extension"), "{}", Cause)
		},
	}
}

#[test]
fn ANameDeclaredTwiceIsRefused() {
	let Broken =
		format!("{}\ninterface HoverShape {{ $again(): void; }}\n", Fixture);

	match Oracle::Fn(
		&Broken,
		"broken.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a duplicated interface was accepted"),

		Err(Cause) => assert!(Cause.contains("declared twice"), "{}", Cause),
	}
}

#[test]
fn TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles() {
	let Root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Oracle-Tree");

	match std::fs::remove_dir_all(&Root) {
		Ok(_) => {},

		Err(_) => {},
	}

	std::fs::create_dir_all(&Root).expect("fixture root");

	std::fs::write(
		Root.join("good.ts"),
		"export interface Good { run(): void; }\n",
	)
	.expect("good module");

	std::fs::write(Root.join("broken.ts"), "const = ;\n")
		.expect("broken module");

	std::fs::write(Root.join("view.vue"), "<template></template>\n")
		.expect("unsupported module");

	let Corpus = Oracle::Tree(&Oracle::Working {
		Root:Root.clone(),

		Label:"0123456789012345678901234567890123456789".to_string(),
	});

	assert_eq!(Corpus.Modules.len(), 1);
	assert_eq!(Corpus.Modules[0].Path, "good.ts");
	assert_eq!(Corpus.Declarations(), 1);
	assert_eq!(Corpus.Proxies(), 0);

	// A module that failed to parse is a skip; a file that is not source at all
	// is only counted, so the skip list keeps meaning "these could not be
	// read".
	assert_eq!(Corpus.Skipped.len(), 1);

	assert_eq!(Corpus.Skipped[0].Path, "broken.ts");

	assert!(!Corpus.Skipped[0].Reason.is_empty());

	assert_eq!(Corpus.Ignored.get("vue"), Some(&1));
}

#[test]
fn WorkingPathsAreSortedSoACorpusIsDeterministic() {
	let Root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Oracle-Sorted");

	match std::fs::remove_dir_all(&Root) {
		Ok(_) => {},

		Err(_) => {},
	}

	std::fs::create_dir_all(&Root).expect("fixture root");

	for Each in ["c.ts", "a.ts", "b.ts"] {
		std::fs::write(
			Root.join(Each),
			"export interface X { run(): void; }\n",
		)
		.expect(Each);
	}

	let Holder =
		Oracle::Working { Root:Root.clone(), Label:"sorted".to_string() };

	// Traversal order is not a canonical identity: the paths must not depend on
	// the order the filesystem happens to return them in.
	let Paths = Oracle::Source::Paths(&Holder).expect("paths");

	assert_eq!(
		Paths,
		vec!["a.ts".to_string(), "b.ts".to_string(), "c.ts".to_string()]
	);
}

/// Runs the whole pinned checkout. Ignored by default: it reads thousands of
/// files, so it is a deliberate act rather than part of the unit gate. Run it
/// with `cargo test -p Rest --test Oracle -- --ignored --nocapture`.
#[test]
#[ignore = "reads the whole upstream checkout"]
fn TheWholePinnedCheckoutIsScanned() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	match Root.is_dir() {
		true => {},

		false => {
			eprintln!("no checkout at {}", Root.display());

			return;
		},
	}

	// The label is a claim about the working tree, not a verified pin: `Tree`
	// observes whatever the source hands it. A Git-backed source is what turns
	// the revision into a fact.
	let Corpus = Oracle::Tree(&Oracle::Working {
		Root:Root.clone(),

		Label:"ae1b7c7c0623bca7060a32be5702ef7a99716391".to_string(),
	});

	let Parsed:usize = Corpus.Modules.len();

	let Skipped:usize = Corpus.Skipped.len();

	println!(
		"modules={} declarations={} proxies={} skipped={} ignored={}",
		Parsed,
		Corpus.Declarations(),
		Corpus.Proxies(),
		Skipped,
		Corpus.Ignored.values().sum::<usize>()
	);

	for Each in &Corpus.Ignored {
		println!("  ignored .{}: {}", Each.0, Each.1);
	}

	for Each in Corpus.Skipped.iter().take(10) {
		println!("  skipped {}: {}", Each.Path, Each.Reason);
	}

	assert!(Parsed > 1000, "the scan read {} modules", Parsed);

	// The general path must still find the surface the specialised extractor
	// measured: 172 proxy bindings in the protocol module alone.
	let Protocol = Corpus
		.Modules
		.iter()
		.find(|Each| Each.Path.ends_with("extHost.protocol.ts"))
		.expect("the protocol module was not scanned");

	assert_eq!(Protocol.Proxies.len(), 172);
}
