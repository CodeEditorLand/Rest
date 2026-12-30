/// The language tokenization Relay methods stay upstream-owned: the Rest
/// accessor exposes a delegate over the upstream `MainThreadLanguages` methods.
/// Mountain's explicit GenericRequest routes and Sky's installer are owned and
/// tested by those Elements; this test checks the Rest-owned accessor only.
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
}
