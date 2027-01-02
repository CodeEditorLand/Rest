//! # Fact::Family: the fact families Rest derives and the inputs each reads
//!
//! ## Contract
//!
//! - `Families()`: every fact family in declaration order with the `Store`
//!   sections it feeds (`Sections`), the generated files the fact pass writes
//!   for it (`Outputs`), the data inputs it reads (`Sources`) and the collector
//!   source paths that implement it (`Code`).
//! - `Of(<File>)`: every family one changed root-relative path can affect: a
//!   data input (`Sources`), a generated output (`Outputs`), a collector source
//!   path (`Code`), a shared fact-stage owner path, or a
//!   `Target/Knowledge.redb#<Section>` selector naming one of its `Sections`.
//! - `Source_Matches(<Source>, <File>)`: `File`/`Directory` path containment,
//!   `Suffix` path suffix, `Glob` segment glob through
//!   `Hosted::Glob::Match_Segments`, and `Scan` (a candidate upstream
//!   TypeScript file through `Fact::Scan::File::Is_Candidate`).
//! - `MUST` derive inputs from the existing owners: `Manifest::Upstream_Root`,
//!   `Scan::File::Is_Candidate`, the `Upstream::*` pointer constants, the
//!   shared `Layout::Manifest::TauriConfiguration` constant and the fact verb's
//!   own paths; no second extraction or hand-written fact row is added.
//! - `MUST NOT` read or write files; matching is pure path classification.
//!
//! ## Limits
//!
//! - Every scan family lists the one upstream `src` scan as its source because
//!   the single OXC pass feeds every collector and merges one cross-file symbol
//!   table; a non-candidate file under the upstream tree (for example a test
//!   fixture or `.json`) affects no scan family.
//! - A `Glob` supports `*`, `?` and `**` segments only; no character classes.
//! - Collector source changes map conservatively to the families that code
//!   implements; a shared fact-stage owner maps to every family.
//!
//! Because: `Maintain::Validate::Impact` maps changed upstream and source files
//! to fact families, artifacts, producers, checks and stages, and Rest owns the
//! one declaration of which inputs feed which fact family.

/// Schema tag of the fact-family declaration.
pub const Schema: &str = "Land.FactFamily/1";

/// The upstream source root Land scans for product facts.
pub const Upstream_Source: &str = "Dependency/Microsoft/Dependency/Editor/src";

/// How one declared family input matches a root-relative changed path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source_Kind {
	/// One root-relative file path (or a directory containing it).
	File,

	/// One root-relative directory tree.
	Directory,

	/// One root-relative path suffix.
	Suffix,

	/// One root-relative segment glob (`*`, `?`, `**`).
	Glob,

	/// One candidate upstream TypeScript source under the declared root.
	Scan,
}

/// One declared input of a fact family.
#[derive(Clone, Copy, Debug)]
pub struct Source {
	/// How `Value` matches a changed path.
	pub Kind: Source_Kind,

	/// The path, directory, suffix, glob or scan root.
	pub Value: &'static str,
}

/// One fact family Rest derives.
#[derive(Clone, Copy, Debug)]
pub struct Family {
	/// Canonical family name (`Service`, `VSCodeSchema`, ...).
	pub Name: &'static str,

	/// `Store` sections the family feeds (`Contract.Service`, ...).
	pub Sections: &'static [&'static str],

	/// Generated files the fact pass writes for the family.
	pub Outputs: &'static [&'static str],

	/// Data inputs the family reads.
	pub Sources: &'static [Source],

	/// Collector source paths that implement the family.
	pub Code: &'static [&'static str],
}

const Scan_Source: Source =
	Source { Kind: Source_Kind::Scan, Value: Upstream_Source };

const Shell_Table: Source = Source {
	Kind: Source_Kind::File,

	Value: "Element/Common/Configuration/Source/Domain/RouteShell/Table.rs",
};

const Route_Catalog: Source = Source {
	Kind: Source_Kind::Directory,

	Value: "Element/Common/Configuration/Source/Domain/Route/Routes",
};

const Lifecycle_File: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
};

const Effect_Domains: Source = Source {
	Kind: Source_Kind::Directory,

	Value: "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
};

const Effect_Channel: Source = Source {
	Kind: Source_Kind::File,

	Value: "Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
};

const Tauri_File: Source = Source {
	Kind: Source_Kind::File,

	Value: Common::Profile::Layout::Manifest::TauriConfiguration::Const,
};

const Language_Features: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/languageFeatures.ts",
};

const ExtHost_API: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.api.impl.ts",
};

const ExtHost_Protocol: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
};

const VSCode_DTS: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts",
};

const Extension_Manifests: Source = Source {
	Kind: Source_Kind::Glob,

	Value: "Dependency/Microsoft/Dependency/Editor/extensions/*/package.json",
};

const Contribution_Proposals: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vs/platform/extensions/common/extensionsApiProposals.ts",
};

const Product_Configuration: Source = Source {
	Kind: Source_Kind::File,

	Value: "Dependency/Microsoft/Dependency/Editor/product.json",
};

const Workbench_Contributions: Source = Source {
	Kind: Source_Kind::Directory,

	Value: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib",
};

const Require_Binaries: Source =
	Source { Kind: Source_Kind::File, Value: "Require/Binaries.json" };

const Require_Packages: Source =
	Source { Kind: Source_Kind::File, Value: "Require/Packages.json" };

const Scan_Code: &[&str] = &[
	"Element/Rest/Configuration/Source/Fact/Scan",
	"Element/Rest/Configuration/Source/Fact/Declaration",
	"Element/Rest/Configuration/Source/Fact/Member",
	"Element/Rest/Configuration/Source/Fact/Analysis",
];

const Surface_Code: &[&str] = &[
	"Element/Rest/Configuration/Source/Fact/Scan",
	"Element/Rest/Configuration/Source/Fact/Declaration",
	"Element/Rest/Configuration/Source/Fact/Member",
	"Element/Rest/Configuration/Source/Fact/Analysis",
	"Element/Rest/Configuration/Source/Fact/Surface",
];

const Prompt_Code: &[&str] = &[
	"Element/Rest/Configuration/Source/Fact/Scan",
	"Element/Rest/Configuration/Source/Fact/Declaration",
	"Element/Rest/Configuration/Source/Fact/Member",
	"Element/Rest/Configuration/Source/Fact/Analysis",
	"Element/Rest/Configuration/Source/Fact/Upstream/PromptLocations",
];

const Constant_Code: &[&str] = &[
	"Element/Rest/Configuration/Source/Fact/Scan",
	"Element/Rest/Configuration/Source/Fact/Declaration",
	"Element/Rest/Configuration/Source/Fact/Member",
	"Element/Rest/Configuration/Source/Fact/Analysis",
	"Element/Rest/Configuration/Source/Fact/Upstream/Constants",
];

const Shared_Code: &[&str] = &[
	"Element/Rest/Configuration/Source/Fact/Manifest.rs",
	"Element/Rest/Configuration/Source/Fact/Stage.rs",
	"Element/Rest/Configuration/Source/Fact/Scan/Cache",
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs",
	"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact",
];

/// Every fact family in declaration order.
pub fn Families() -> &'static [Family] {
	static ROWS: &[Family] = &[
		Family {
			Name: "Service",

			Sections: &["Contract.Service"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Consumer",

			Sections: &["Projection.Consumer"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Channel",

			Sections: &["Contract.Channel"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Schema",

			Sections: &["Contract.Schema"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Proxy",

			Sections: &["Contract.Proxy"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Condition",

			Sections: &["Contract.Condition"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Command",

			Sections: &["Contract.Command"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Keybinding",

			Sections: &["Inventory.Keybinding"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "ExtensionPoint",

			Sections: &["Interface.ExtensionPoint"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Menu",

			Sections: &["Inventory.Menu"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "StateFamily",

			Sections: &["Lifecycle.StateFamily"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Event",

			Sections: &["Lifecycle.Event"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "Surface",

			Sections: &["Inventory.Surface"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Surface_Code,
		},
		Family {
			Name: "Mined",

			Sections: &["Knowledge.Mined"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Scan_Code,
		},
		Family {
			Name: "PromptLocation",

			Sections: &["Upstream.PromptLocation"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Prompt_Code,
		},
		Family {
			Name: "Constant",

			Sections: &["Upstream.Constant"],

			Outputs: &[],

			Sources: &[Scan_Source],

			Code: Constant_Code,
		},
		Family {
			Name: "RouteShell",

			Sections: &["Upstream.RouteShell"],

			Outputs: &[],

			Sources: &[Shell_Table, Route_Catalog],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/RouteShell",
			],
		},
		Family {
			Name: "LifecyclePhase",

			Sections: &["Upstream.LifecyclePhase"],

			Outputs: &[],

			Sources: &[Lifecycle_File],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/LifecyclePhase",
			],
		},
		Family {
			Name: "EffectClaim",

			Sections: &["Upstream.EffectClaim", "Upstream.EffectClaimSnapshot"],

			Outputs: &[],

			Sources: &[Effect_Domains, Effect_Channel],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaims",
				"Element/Rest/Configuration/Source/Fact/Upstream/EffectClaimPolicy",
			],
		},
		Family {
			Name: "TauriConfig",

			Sections: &["Upstream.TauriConfig"],

			Outputs: &[],

			Sources: &[Tauri_File],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig",
			],
		},
		Family {
			Name: "VSCodeSchema",

			Sections: &[
				"Upstream.VSCodeSchema",
				"Upstream.VSCodeProtocol",
				"Upstream.VSCodeProtocolChannel",
				"Upstream.VSCodeProtocolShape",
				"Upstream.VSCodeProtocolMethod",
				"Upstream.VSCodeProtocolAlias",
				"Upstream.VSCodeProtocolProxyOrder",
				"Upstream.VSCodeProtocolInventory",
				"Upstream.VSCodeProtocolProxy",
				"Upstream.VSCodeSchemaInterface",
				"Upstream.VSCodeSchemaMethod",
				"Upstream.VSCodeSchemaAPI",
				"Upstream.VSCodeSchemaType",
				"Upstream.VSCodeSchemaMeta",
				"Upstream.VSCodeType",
				"Upstream.VSCodeAPI",
				"Upstream.VSCodeDTS",
				"Upstream.VSCodeDTSSurface",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
				"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
			],

			Sources: &[
				Language_Features,
				ExtHost_API,
				ExtHost_Protocol,
				VSCode_DTS,
			],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema",
				"Element/Rest/Configuration/Source/Schema",
			],
		},
		Family {
			Name: "Contribution",

			Sections: &[
				"Upstream.Contribution",
				"Upstream.ContributionMeta",
				"Upstream.ContributionExtension",
				"Upstream.ContributionLanguage",
				"Upstream.ContributionView",
				"Upstream.ContributionViewContainer",
				"Upstream.ContributionContextKey",
				"Upstream.ContributionConfigurationKey",
				"Upstream.ContributionAPIProposal",
				"DerivedConfigurationModel",
				"DerivedContributionRegistry",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",
				"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
				"Element/Sky/Source/Generated/ContributionRegistry.ts",
			],

			Sources: &[
				Extension_Manifests,
				Contribution_Proposals,
				Scan_Source,
			],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/Contribution",
			],
		},
		Family {
			Name: "Extension",

			Sections: &["Interface.Extension", "Inventory.Surface"],

			Outputs: &[],

			Sources: &[Extension_Manifests],

			Code: &["Element/Rest/Configuration/Source/Extension"],
		},
		Family {
			Name: "Require",

			Sections: &["Runtime.Require"],

			Outputs: &[],

			Sources: &[Require_Binaries, Require_Packages],

			Code: &["Substrate/Store/Source/Runtime/Require.rs"],
		},
		Family {
			Name: "FeatureArea",

			Sections: &["Upstream.FeatureArea"],

			Outputs: &[],

			Sources: &[
				Extension_Manifests,
				VSCode_DTS,
				Product_Configuration,
				Workbench_Contributions,
			],

			Code: &[
				"Element/Rest/Configuration/Source/Fact/Upstream/FeatureArea",
			],
		},
	];

	ROWS
}

/// Every family one changed root-relative path can affect, in declaration
/// order.
pub fn Of(File: &str) -> Vec<&'static Family> {
	let Text = File.trim().replace('\\', "/");

	let mut Normal = Text.as_str();

	while let Some(Rest) = Normal.strip_prefix("./") {
		Normal = Rest;
	}

	if Normal.is_empty() {
		return Vec::new();
	}

	if Normal == Common::Profile::Layout::Build::StoreFile::Const {
		return Families().iter().collect();
	}

	if let Some(Section) =
		Common::Profile::Layout::Build::StoreFile::Strip_Selector(Normal)
	{
		return Of_Section(Section);
	}

	if Shared_Code.iter().any(|Each| Path_Matches(Normal, Each)) {
		return Families().iter().collect();
	}

	Families()
		.iter()
		.filter(|Each| {
			Each.Sources.iter().any(|Source| Source_Matches(Source, Normal))
				|| Each.Code.iter().any(|Path| Path_Matches(Normal, Path))
				|| Each
					.Outputs
					.iter()
					.any(|Output| Output_Matches(Output, Normal))
		})
		.collect()
}

/// Every family one `Target/Knowledge.redb#<Section>` selector or bare section
/// name names, in declaration order.
pub fn Of_Section(Section: &str) -> Vec<&'static Family> {
	let Section = Section.trim();

	let Section = Common::Profile::Layout::Build::StoreFile::Strip_Selector(Section)
		.unwrap_or(Section)
		.trim();

	if Section.is_empty() {
		return Families().iter().collect();
	}

	Families()
		.iter()
		.filter(|Each| {
			Each.Sections
				.iter()
				.any(|Declared| Section_Matches(Section, Declared))
		})
		.collect()
}

/// Whether one declared family source matches a root-relative changed path.
pub fn Source_Matches(Source: &Source, File: &str) -> bool {
	let File = File.trim_end_matches('/');

	let Value = Source.Value.trim_end_matches('/');

	if File.is_empty() || Value.is_empty() {
		return false;
	}

	match Source.Kind {
		Source_Kind::File | Source_Kind::Directory => {
			if Path_Matches(File, Value) {
				return true;
			}

			let Root = crate::Fact::Upstream::Identity::Configured_Root();

			if Root != crate::Fact::Upstream::Identity::Default_Root {
				let Remapped = crate::Fact::Upstream::Identity::Input_Relative(
					Value, &Root,
				);

				return Path_Matches(File, &Remapped);
			}

			false
		},

		Source_Kind::Suffix => File.ends_with(Value),

		Source_Kind::Glob => {
			let Pattern: Vec<&str> = Value.split('/').collect();

			let Entry: Vec<&str> = File.split('/').collect();

			if Hosted::Glob::Match_Segments::Fn(&Pattern, &Entry) {
				return true;
			}

			let Root = crate::Fact::Upstream::Identity::Configured_Root();

			if Root != crate::Fact::Upstream::Identity::Default_Root {
				let Remapped = crate::Fact::Upstream::Identity::Input_Relative(
					Value, &Root,
				);

				let Pattern: Vec<&str> = Remapped.split('/').collect();

				return Hosted::Glob::Match_Segments::Fn(&Pattern, &Entry);
			}

			false
		},

		Source_Kind::Scan => {
			let Root = crate::Fact::Upstream::Identity::Configured_Root();

			let Default_Prefix = format!("{Value}/");

			let Active_Prefix = format!("{Root}/src/");

			match File
				.strip_prefix(&Default_Prefix)
				.or_else(|| File.strip_prefix(&Active_Prefix))
			{
				Some(Relative) => {
					crate::Fact::Scan::File::Is_Candidate::Fn(Relative)
				},

				None => false,
			}
		},
	}
}

fn Section_Matches(Section: &str, Declared: &str) -> bool {
	Section == Declared
		|| Section
			.strip_prefix(Declared)
			.is_some_and(|Rest| Rest.starts_with('.') || Rest.starts_with('/'))
}

fn Output_Matches(Output: &str, File: &str) -> bool {
	let Path = Output.split('#').next().unwrap_or("").trim();

	!Path.is_empty() && Path_Matches(File, Path)
}

fn Path_Matches(File: &str, Target: &str) -> bool {
	let File = File.trim_end_matches('/');

	let Target = Target.trim_end_matches('/');

	if File.is_empty() || Target.is_empty() {
		return false;
	}

	File == Target
		|| File.starts_with(&format!("{Target}/"))
		|| Target.starts_with(&format!("{File}/"))
}
