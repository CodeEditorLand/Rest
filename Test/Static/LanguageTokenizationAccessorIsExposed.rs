/// The language tokenization Relay methods stay upstream-owned: the Rest
/// accessor exposes a delegate over the upstream `MainThreadLanguages` methods,
/// Mountain's explicit GenericRequest routes forward both calls to Sky, and
/// Sky's installer answers them through the delegate.
#[test]
pub fn Fn() {

	let Accessor = include_str!(
		"../../Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"
	);

	assert!(
		Accessor.contains(
			"import { MainThreadLanguages } from \"../api/browser/mainThreadLanguages.js\";"
		),

		"the accessor imports the upstream MainThreadLanguages class from the workbench tree"
	);

	assert!(
		Accessor.contains(
			"import { ITextMateTokenizationService } from \"../services/textMate/browser/textMateTokenizationFeature.js\";"
		),

		"the accessor imports the upstream TextMate tokenization service decorator"
	);

	assert!(Accessor.contains("const CreateMainThreadLanguagesDelegate ="));

	assert!(
		Accessor.contains("Object.create(MainThreadLanguages.prototype)"),

		"the delegate reuses the upstream prototype instead of reimplementing tokenization"
	);

	for Field in [
		"Delegate._languageService = LanguageService;",

		"Delegate._modelService = ModelService;",

		"Delegate._textMateService = TextMateService;",
	] {
		assert!(Accessor.contains(Field), "delegate wiring missing: {Field}");
	}

	assert!(
		Accessor.contains("get MainThreadLanguages()"),

		"the accessor publishes the lazy MainThreadLanguages delegate on __CEL_SERVICES__"
	);

	let Upstream = include_str!(
		"../../../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThreadLanguages.ts"
	);

	assert!(Upstream.contains(
		"async $tokensAtPosition(resource: UriComponents, position: IPosition)"
	));

	assert!(Upstream.contains(
		"async $computeFullSyntaxHighlighting(source: string, languageId: string)"
	));

	assert!(
		Upstream.contains(
			"this._textMateService.createTokenizer(resolvedLanguageId)"
		),

		"the upstream implementation owns TextMate tokenization"
	);

	let Route = include_str!(
		"../../../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher/Route.rs"
	);

	let Routes = include_str!(
		"../../../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher/Routes.rs"
	);

	let Dispatcher = include_str!(
		"../../../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher.rs"
	);

	for Variant in ["ComputeFullSyntaxHighlighting", "TokensAtPosition"] {
		assert!(Route.contains(&format!("{Variant},")));

		assert!(Dispatcher.contains(&format!("Enum::{Variant} =>")));
	}

	for Wire in [
		"(\"computeFullSyntaxHighlighting\", Route::ComputeFullSyntaxHighlighting)",

		"(\"tokensAtPosition\", Route::TokensAtPosition)",
	] {
		assert!(
			Routes.contains(Wire),

			"the explicit route table is missing: {Wire}"
		);
	}

	let Compute = include_str!(
		"../../../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Languages/ComputeFullSyntaxHighlighting.rs"
	);

	let Tokens = include_str!(
		"../../../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Languages/TokensAtPosition.rs"
	);

	assert!(
		Compute.contains("\"sky://language/computeFullSyntaxHighlighting\""),

		"the compute handler awaits Sky's compute channel"
	);

	assert!(
		Tokens.contains("\"sky://language/tokensAtPosition\""),

		"the token handler awaits Sky's token channel"
	);

	for Handler in [Compute, Tokens] {
		assert!(Handler.contains("SendUserInterfaceRequest("));

		assert!(Handler.contains(".await"));

		assert!(Handler.contains("Reply.get(\"Error\")"));
	}

	let Installer = include_str!(
		"../../../Sky/Source/Function/Sky/Bridge/InstallLanguageTokenization.ts"
	);

	assert!(
		Installer.contains("\"sky://language/computeFullSyntaxHighlighting\"")
	);

	assert!(Installer.contains("\"sky://language/tokensAtPosition\""));

	assert!(Installer.contains("Delegate.$computeFullSyntaxHighlighting("));

	assert!(Installer.contains("Delegate.$tokensAtPosition("));

	assert!(Installer.contains("ResolveUIRequest(RequestIdentifier, Result)"));

	assert!(Installer.contains("ErrorReply(Failure)"));

	let Bridge = include_str!(
		"../../../Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts"
	);

	assert!(Bridge.contains("RunInstaller(\"InstallLanguageTokenization\""));

	assert!(Bridge.contains("../InstallLanguageTokenization.js"));
}
