//! # Test::TestBuild::DeterministicAndCacheHit: identical inputs produce byte-identical artifact and certificate; a second pass hits the compile cache and a fresh target gets the same bytes
//!
//! Identical inputs produce byte-identical artifact and certificate; a second
//! pass is served by the content-addressed compile cache; a fresh target gets
//! the same bytes.

use LibraryRest::Test::Build::{Program, Run};

use super::Support;

#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path();

	let Upstream = Support::Synthetic_Upstream(Root);

	let Dependency = Upstream.to_string_lossy().into_owned();

	let Selected = vec!["vs/x/test".to_string()];

	let Target_A = Root.join("TargetA");

	let Target_A_Text = Target_A.to_string_lossy().into_owned();

	let First = Run::Fn_With(
		&Target_A_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("first build");

	assert_eq!(First.Cached, 0, "a fresh target compiles every module");

	let Artifact_At = Target_A.join(Program::Artifact_Relative_Target);

	let Certificate_At = Target_A.join(Program::Certificate_Relative_Target);

	let Artifact_First =
		std::fs::read_to_string(&Artifact_At).expect("artifact A");

	let Certificate_First =
		std::fs::read_to_string(&Certificate_At).expect("certificate A");

	// Second pass on the same target: cache hit, identical bytes.
	let Second = Run::Fn_With(
		&Target_A_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("second build");

	assert_eq!(
		Second.Cached, Second.Compiled,
		"every compiled module is served from the cache"
	);

	assert!(Second.Cached >= 2);

	assert_eq!(Second.Artifact_Digest, First.Artifact_Digest);

	assert_eq!(Second.Certificate_Digest, First.Certificate_Digest);

	assert_eq!(
		std::fs::read_to_string(&Artifact_At).expect("artifact A again"),
		Artifact_First,
		"artifact is byte-identical across passes"
	);

	assert_eq!(
		std::fs::read_to_string(&Certificate_At).expect("certificate A again"),
		Certificate_First,
		"certificate is byte-identical across passes"
	);

	// Fresh target, same upstream/config: same content-addressed bytes (no
	// absolute paths, timestamps, worker counts or cache flags leak in).
	let Target_B = Root.join("TargetB");

	let Target_B_Text = Target_B.to_string_lossy().into_owned();

	let Fresh = Run::Fn_With(
		&Target_B_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("fresh target build");

	assert_eq!(Fresh.Cached, 0);

	assert_eq!(Fresh.Artifact_Digest, First.Artifact_Digest);

	assert_eq!(Fresh.Certificate_Digest, First.Certificate_Digest);

	assert_eq!(
		std::fs::read_to_string(
			Target_B.join(Program::Artifact_Relative_Target)
		)
		.expect("artifact B"),
		Artifact_First
	);

	assert_eq!(
		std::fs::read_to_string(
			Target_B.join(Program::Certificate_Relative_Target)
		)
		.expect("certificate B"),
		Certificate_First
	);

	// A source edit changes the plan, the artifact and the certificate.
	Support::Write(
		&Upstream,
		"src/vs/x/test/common/helper.ts",
		"export const H: number = 2;\n",
	);

	let Changed = Run::Fn_With(
		&Target_B_Text,
		&Dependency,
		"out",
		"src",
		&Support::Config(),
		&Selected,
	)
	.expect("changed build");

	assert_ne!(Changed.Artifact_Digest, First.Artifact_Digest);

	assert_ne!(Changed.Certificate_Digest, First.Certificate_Digest);

	assert_ne!(Changed.Plan_Digest, First.Plan_Digest);

	assert_eq!(
		Changed.Cached, 1,
		"only the unchanged test module hits the cache"
	);
}
