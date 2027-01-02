//! # Test::Fact::Consts::ConstsScanResolvesImportedChannelName: the cross-file constant table resolves an imported channel-name constant

/// The cross-file constant table resolves an imported channel-name constant.
#[test]
pub fn Fn() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src");

	let Decl =
		Root.join("vs/platform/files/common/diskFileSystemProviderClient.ts");

	let Use = Root.join("vs/code/electron-main/app.ts");

	let Decl_Text =
		std::fs::read_to_string(&Decl).expect("the declaration module reads");

	let Use_Text = std::fs::read_to_string(&Use).expect("the use module reads");

	assert_eq!(
		LibraryRest::Fact::Member::Consts::Scan::Fn(&[
			(&Decl, &Decl_Text),
			(&Use, &Use_Text)
		])
		.get("LOCAL_FILE_SYSTEM_CHANNEL_NAME")
		.map(|Each| Each.as_str()),
		Some("localFilesystem"),
		"the imported channel-name constant resolves"
	);
}
