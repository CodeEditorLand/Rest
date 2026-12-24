use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `Configuration::Stage::Bundle::Struct` defaults and constructors keep every option
/// explicit, and only `SingleFile` skips bundling.
#[test]
pub fn Fn() {
	let Config = Configuration::Stage::Bundle::Struct::default();

	assert_eq!(Config.Mode, Bundle::Mode::Enum::SingleFile);

	assert_eq!(Config.OutputDir, "out");

	assert_eq!(Config.OutputFile, "{name}.js");

	assert!(Config.SourceMap);

	assert!(!Config.InlineSourceMap);

	assert!(!Config.Minify);

	assert!(Config.TreeShaking);

	assert_eq!(Config.Target, "esnext");

	assert_eq!(Config.Format, "esmodule");

	assert_eq!(Config.Platform, "browser");

	assert!(!Config.Declarations);

	assert!(!Config.Watch);

	assert!(Config.Externals.is_empty());

	assert!(Config.Entries.is_empty());

	assert!(!Config.SplitChunks);

	assert!(Config.Alias.is_empty());

	assert!(Config.Define.is_empty());

	assert!(Config.Banner.is_none());

	assert!(!Config.KeepNames);

	assert!(!Config.Requires());

	assert!(Configuration::Stage::Bundle::Struct::Bundle().Requires());

	assert!(Configuration::Stage::Bundle::Struct::Rolldown().Requires());

	assert!(Configuration::Stage::Bundle::Struct::Watch().Requires());
}
