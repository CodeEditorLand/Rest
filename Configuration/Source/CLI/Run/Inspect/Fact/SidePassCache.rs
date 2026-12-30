//! # CLI::Run::Inspect::Fact::SidePassCache: semantic per-derivation side-pass cache
//!
//! ## Contract
//!
//! - `Kind`: the closed set of Rest Fact side-pass derivations (RouteShell,
//!   LifecyclePhase, EffectClaims, TauriConfig, Contribution, ExtensionCatalog,
//!   Require, VSCodeSchema). Each kind owns its semantic input digest (exact
//!   upstream files/trees it reads, missing inputs contribute a `missing`
//!   marker), output family list (Store family tables it publishes), optional
//!   generated file outputs (VSCodeSchema), semantic generator version and
//!   configuration digest (schema, kind version and output family schemas).
//! - `Probe(Manager, Root, Kind, Input_Digest, Snapshot) -> Decision`: probes
//!   the shared `Hosted::Stage::Cache` slot for the kind. A hit requires the
//!   recorded virtual output row (`fact:Rest.Fact.SidePass.<Name>#Output`) to
//!   match the current canonical digests of the kind's output families and
//!   generated files computed from one `Store::Foundation::Family::Snapshot`.
//!   ExtensionCatalog also verifies its cached contribution surfaces object
//!   (`Target/Knowledge.redb#Rest.Fact.SidePass.extensionCatalog.Surfaces`,
//!   postcard-encoded `Vec<Store::Inventory::Surface::Type>`), so a missing or
//!   corrupt object is a miss. A stale input, changed/missing output, corrupt
//!   marker or disabled cache misses with the shared `Why_Rebuilt` reason.
//! - `Record(Manager, Root, Kind, Input_Digest, Snapshot, Catalog_Surfaces)`
//!   records the current output rows for a successfully published kind through
//!   `Hosted::Stage::Cache::Record`/`Record_With`; ExtensionCatalog stores its
//!   surfaces as a content-addressed section object so collection references
//!   it. Recording is best effort and never fails the publish.
//! - `Cached_Surfaces(Manager, Outputs)` decodes the ExtensionCatalog surfaces
//!   object from a hit marker for the post-batch surface merge.
//!
//! ## Limits
//!
//! - The marker is advisory: a missing/corrupt cache or output always misses
//!   and re-derives; output digests verify current store tables and files, so
//!   tampering or removing rows/files forces recomputation.
//! - Input digests use `Hosted::Digest::Tree` (metadata-validated scanner);
//!   Contribution/ExtensionCatalog include the Editor extensions manifests and
//!   (Contribution) the Editor `src` tree, so unrelated Editor `src` changes
//!   over-invalidate Contribution rather than risking stale rows.
//! - Generator `Version` constants are bumped when a derivation or cached
//!   payload codec changes; schema changes also alter `Configuration_Digest`.

use std::path::Path;

/// Schema tag of one side-pass cache identity.
pub const Schema:&str = "land.fact-side-pass-cache/1";

/// Shared stage-cache namespace of side-pass derivations.
pub const Namespace:&str = "rest-fact-side-pass";

/// Cache section selector of the ExtensionCatalog contribution surfaces.
pub const Catalog_Surfaces_At:&str =
    "Target/Knowledge.redb#Rest.Fact.SidePass.extensionCatalog.Surfaces";

/// Relative path of the generated Mountain API projection.
pub const VSCode_API_Output:&str =
    "Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs";

/// Relative path of the generated Mountain d.ts projection.
pub const VSCode_Dts_Output:&str =
    "Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs";

/// One Rest Fact side-pass derivation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    RouteShell,

    LifecyclePhase,

    EffectClaims,

    TauriConfig,

    Contribution,

    ExtensionCatalog,

    Require,

    VSCodeSchema,
}

impl Kind {
    /// Every side-pass kind in stable publish order.
    pub fn All() -> [Kind; 8] {
        [
            Kind::RouteShell,
            Kind::LifecyclePhase,
            Kind::EffectClaims,
            Kind::TauriConfig,
            Kind::Contribution,
            Kind::ExtensionCatalog,
            Kind::Require,
            Kind::VSCodeSchema,
        ]
    }

    /// The canonical cache slot and diagnostic name.
    pub fn Name(&self) -> &'static str {
        match self {
            Kind::RouteShell => "routeShell",
            Kind::LifecyclePhase => "lifecyclePhase",
            Kind::EffectClaims => "effectClaims",
            Kind::TauriConfig => "tauriConfig",
            Kind::Contribution => "contribution",
            Kind::ExtensionCatalog => "extensionCatalog",
            Kind::Require => "require",
            Kind::VSCodeSchema => "vscodeSchema",
        }
    }

    /// Semantic generator version; bump when the derivation or cached payload
    /// codec changes.
    pub fn Version(&self) -> &'static str {
        match self {
            Kind::RouteShell => "1",
            Kind::LifecyclePhase => "1",
            Kind::EffectClaims => "1",
            Kind::TauriConfig => "1",
            Kind::Contribution => "1",
            Kind::ExtensionCatalog => "1",
            Kind::Require => "1",
            Kind::VSCodeSchema => "1",
        }
    }

    /// Store families the derivation publishes.
    pub fn Output_Families(&self) -> &'static [&'static str] {
        match self {
            Kind::RouteShell => &["RouteShell"],
            Kind::LifecyclePhase => &["LifecyclePhase"],
            Kind::EffectClaims => &["EffectClaim"],
            Kind::TauriConfig => &["TauriConfig"],
            Kind::Contribution => &[
                "ContributionMeta",
                "ContributionExtension",
                "ContributionConfigurationKey",
                "ContributionView",
                "ContributionViewContainer",
                "ContributionContextKey",
                "ContributionAPIProposal",
                "ContributionWorkbenchModule",
            ],
            Kind::ExtensionCatalog => &["Extension"],
            Kind::Require => &["Require"],
            Kind::VSCodeSchema => &[
                "VSCodeProtocolChannel",
                "VSCodeProtocolShape",
                "VSCodeProtocolMethod",
                "VSCodeProtocolAlias",
                "VSCodeProtocolProxyOrder",
                "VSCodeProtocolProxy",
                "VSCodeProtocolInventory",
                "VSCodeSchemaInterface",
                "VSCodeSchemaMethod",
                "VSCodeSchemaAPI",
                "VSCodeSchemaType",
                "VSCodeSchemaMeta",
                "VSCodeType",
                "VSCodeAPI",
                "VSCodeDTS",
                "VSCodeDTSSurface",
            ],
        }
    }

    /// Generated files the derivation writes beside its store rows.
    pub fn Output_Files(&self) -> &'static [&'static str] {
        match self {
            Kind::VSCodeSchema => &[VSCode_API_Output, VSCode_Dts_Output],
            _ => &[],
        }
    }

    /// The virtual output row recorded for this kind.
    pub fn Output_At(&self) -> String {
        format!("fact:Rest.Fact.SidePass.{}#Output", self.Name())
    }

    /// Semantic generator identity of this kind.
    pub fn Generator(&self) -> String {
        format!("Rest.Fact.SidePass.{}@{}:{Schema}", self.Name(), self.Version())
    }

    /// Semantic configuration digest: schema, kind version, output family
    /// schemas and generated file selectors.
    pub fn Configuration_Digest(&self) -> String {
        let mut Parts:Vec<String> = vec![
            format!("schema={Schema}"),
            format!("kind={}", self.Name()),
            format!("version={}", self.Version()),
        ];

        let Families = Store::Foundation::Family::All::Fn();

        for Family in self.Output_Families() {
            let Schema = Families
                .iter()
                .find(|Each| Each.Name == *Family)
                .map(|Each| Each.Schema)
                .unwrap_or("unknown");

            Parts.push(format!("family={Family}:{Schema}"));
        }

        for File in self.Output_Files() {
            Parts.push(format!("file={File}"));
        }

        let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

        Hosted::Stage::Digest_Parts(&Refs)
    }

    /// Semantic digest of the exact upstream inputs this derivation reads.
    pub fn Input_Digest(&self, Root:&Path) -> String {
        let Editor = Root.join(crate::Fact::Manifest::Upstream_Root);

        let mut Parts:Vec<String> = Vec::new();

        match self {
            Kind::RouteShell => {
                Parts.push(File_Part(
                    Root,
                    "Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",
                ));
            },

            Kind::LifecyclePhase => {
                Parts.push(Editor_File_Part(
                    &Editor,
                    "src/vs/workbench/services/lifecycle/common/lifecycle.ts",
                ));
            },

            Kind::EffectClaims => {
                Parts.push(Directory_Part(
                    Root,
                    "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
                ));

                Parts.push(File_Part(
                    Root,
                    "Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
                ));
            },

            Kind::TauriConfig => {
                Parts.push(File_Part(
                    Root,
                    Common::Profile::Layout::Manifest::TauriConfiguration::Const,
                ));
            },

            Kind::Contribution => {
                Parts.push(Extension_Manifests_Part(&Editor, false));

                Parts.push(Source_Tree_Part(&Editor));
            },

            Kind::ExtensionCatalog => {
                Parts.push(Extension_Manifests_Part(&Editor, true));
            },

            Kind::Require => {
                Parts.push(File_Part(Root, "Require/Binaries.json"));

                Parts.push(File_Part(Root, "Require/Packages.json"));
            },

            Kind::VSCodeSchema => {
                for Relative in [
                    "src/vs/editor/common/services/languageFeatures.ts",
                    "src/vs/workbench/api/common/extHost.api.impl.ts",
                    "src/vs/workbench/api/common/extHost.protocol.ts",
                    "src/vscode-dts/vscode.d.ts",
                ] {
                    Parts.push(Editor_File_Part(&Editor, Relative));
                }
            },
        }

        let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

        Hosted::Stage::Digest_Parts(&Refs)
    }
}

/// Result of one side-pass cache probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// The derivation output rows/files are current for the input digest.
    Hit { Input_Digest:String, Outputs:Vec<Hosted::Stage::Cache::Output> },

    /// The derivation must run.
    Miss {
        Input_Digest:String,
        Cache:Hosted::Stage::Cache_Status,
        Why:Hosted::Stage::Why_Rebuilt,
    },
}

impl Decision {
    /// Whether the derivation and its publish pass can be skipped.
    pub fn Is_Hit(&self) -> bool { matches!(self, Decision::Hit { .. }) }

    /// The semantic input digest this decision was probed with.
    pub fn Input_Digest(&self) -> &str {
        match self {
            Decision::Hit { Input_Digest, .. } => Input_Digest,
            Decision::Miss { Input_Digest, .. } => Input_Digest,
        }
    }

    /// Recorded outputs of a hit (empty on a miss).
    pub fn Outputs(&self) -> &[Hosted::Stage::Cache::Output] {
        match self {
            Decision::Hit { Outputs, .. } => Outputs,
            Decision::Miss { .. } => &[],
        }
    }

    /// Rebuild reason of a miss (`Current` on a hit).
    pub fn Why(&self) -> Hosted::Stage::Why_Rebuilt {
        match self {
            Decision::Hit { .. } => Hosted::Stage::Why_Rebuilt::Current,
            Decision::Miss { Why, .. } => *Why,
        }
    }

    /// Cache outcome of this decision.
    pub fn Cache(&self) -> Hosted::Stage::Cache_Status {
        match self {
            Decision::Hit { .. } => Hosted::Stage::Cache_Status::Hit,
            Decision::Miss { Cache, .. } => *Cache,
        }
    }
}

fn Identity(Kind:Kind, Input_Digest:&str) -> Hosted::Stage::Cache::Identity {
    Hosted::Stage::Cache::Identity::New(Namespace, Kind.Name(), &Kind.Generator())
        .With_Input(Input_Digest)
        .With_Configuration(&Kind.Configuration_Digest())
}

fn File_Part(Root:&Path, Relative:&str) -> String {
    match Hosted::Digest::Tree::File(&Root.join(Relative)) {
        Ok((Digest, Bytes)) => format!("file={Relative}:{Digest}:{Bytes}"),
        Err(_) => format!("file={Relative}:missing"),
    }
}

fn Directory_Part(Root:&Path, Relative:&str) -> String {
    match Hosted::Digest::Tree::Directory(&Root.join(Relative)) {
        Ok((Digest, Bytes)) => format!("directory={Relative}:{Digest}:{Bytes}"),
        Err(_) => format!("directory={Relative}:missing"),
    }
}

fn Editor_File_Part(Editor:&Path, Relative:&str) -> String {
    match Hosted::Digest::Tree::File(&Editor.join(Relative)) {
        Ok((Digest, Bytes)) => format!("editor={Relative}:{Digest}:{Bytes}"),
        Err(_) => format!("editor={Relative}:missing"),
    }
}

fn Extension_Manifests_Part(Editor:&Path, Include_Server:bool) -> String {
    let Root = Editor.join("extensions");

    let Ok(Entries) = std::fs::read_dir(&Root) else {
        return String::from("extensions=missing");
    };

    let mut Names:Vec<String> = Entries
        .flatten()
        .filter_map(|Each| {
            let Path = Each.path();

            if !Path.is_dir() {
                return None;
            }

            let Name = Path.file_name()?.to_str()?.to_string();

            if Name.starts_with('.') || Name == "node_modules" {
                return None;
            }

            Some(Name)
        })
        .collect();

    Names.sort();

    let mut Parts:Vec<String> = Vec::new();

    for Name in Names {
        let Manifest = Root.join(&Name).join("package.json");

        match Hosted::Digest::Tree::File(&Manifest) {
            Ok((Digest, Bytes)) => {
                Parts.push(format!("manifest={Name}:{Digest}:{Bytes}"));
            },
            Err(_) => Parts.push(format!("manifest={Name}:missing")),
        }

        if Include_Server {
            let Server = Root.join(&Name).join("server").join("package.json");

            match Hosted::Digest::Tree::File(&Server) {
                Ok((Digest, Bytes)) => {
                    Parts.push(format!("server={Name}:{Digest}:{Bytes}"));
                },
                Err(_) => Parts.push(format!("server={Name}:missing")),
            }
        }
    }

    let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

    format!("extensions={}", Hosted::Stage::Digest_Parts(&Refs))
}

fn Source_Tree_Part(Editor:&Path) -> String {
    match Hosted::Digest::Tree::Directory(&Editor.join("src")) {
        Ok((Digest, Bytes)) => format!("source={Digest}:{Bytes}"),
        Err(_) => String::from("source=missing"),
    }
}

fn Family_Digest(
    Kind:&Kind,

    Snapshot:&Store::Foundation::Family::Snapshot::Type,
) -> Option<String> {
    let mut Parts:Vec<String> = Vec::with_capacity(Kind.Output_Families().len());

    for Family in Kind.Output_Families() {
        let Digest = Snapshot.Digest(Family).ok()?;

        Parts.push(format!("{Family}={Digest}"));
    }

    let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

    Some(Hosted::Stage::Digest_Parts(&Refs))
}

fn Combined_Output_Digest(
    Kind:&Kind,

    Root:&Path,

    Snapshot:&Store::Foundation::Family::Snapshot::Type,
) -> Option<String> {
    let mut Parts:Vec<String> = vec![format!(
        "families={}",
        Family_Digest(Kind, Snapshot)?
    )];

    for File in Kind.Output_Files() {
        match Hosted::Digest::Tree::File(&Root.join(File)) {
            Ok((Digest, Bytes)) => {
                Parts.push(format!("file={File}:{Digest}:{Bytes}"));
            },
            Err(_) => return None,
        }
    }

    let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

    Some(Hosted::Stage::Digest_Parts(&Refs))
}

fn Outputs_Current(
    Manager:&Hosted::Cache::Manager::Manager,

    Root:&Path,

    Kind:Kind,

    Outputs:&[Hosted::Stage::Cache::Output],

    Snapshot:Option<&Store::Foundation::Family::Snapshot::Type>,
) -> Hosted::Stage::Cache::Output_State {
    use Hosted::Stage::Cache::Output_State;

    let Some(Snapshot) = Snapshot else {
        return Output_State::Missing;
    };

    if Kind == Kind::ExtensionCatalog {
        if Outputs.len() != 2 {
            return Output_State::Missing;
        }

        let Rows = Outputs.iter().find(|Each| Each.At == Kind.Output_At());

        let Surfaces = Outputs.iter().find(|Each| Each.At == Catalog_Surfaces_At);

        let (Some(Rows), Some(Surfaces)) = (Rows, Surfaces) else {
            return Output_State::Changed;
        };

        let Some(Current) = Family_Digest(&Kind, Snapshot) else {
            return Output_State::Missing;
        };

        if Rows.Digest != Current {
            return Output_State::Changed;
        }

        let Decoded = Hosted::Stage::Cache::Read_Object(Manager, &Surfaces.Digest)
            .and_then(|Bytes| {
                postcard::from_bytes::<Vec<Store::Inventory::Surface::Type>>(&Bytes).ok()
            });

        if Decoded.is_none() {
            return Output_State::Missing;
        }

        return Output_State::Current;
    }

    if Outputs.len() != 1 || Outputs[0].At != Kind.Output_At() {
        return Output_State::Missing;
    }

    match Combined_Output_Digest(&Kind, Root, Snapshot) {
        Some(Digest) if Digest == Outputs[0].Digest => Output_State::Current,

        Some(_) => Output_State::Changed,

        None => Output_State::Missing,
    }
}

/// Probe one side-pass derivation against the shared stage cache.
pub fn Probe(
    Manager:&Hosted::Cache::Manager::Manager,

    Root:&Path,

    Kind:Kind,

    Input_Digest:&str,

    Snapshot:Option<&Store::Foundation::Family::Snapshot::Type>,
) -> Decision {
    let Identity = Identity(Kind, Input_Digest);

    let Probed = Hosted::Stage::Cache::Probe(Manager, &Identity, |Outputs| {
        Outputs_Current(Manager, Root, Kind, Outputs, Snapshot)
    });

    match Probed {
        Hosted::Stage::Cache::Probe::Hit(Marker) => Decision::Hit {
            Input_Digest:Input_Digest.to_string(),
            Outputs:Marker.Outputs,
        },

        Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
            Decision::Miss {
                Input_Digest:Input_Digest.to_string(),
                Cache,
                Why,
            }
        },
    }
}

/// Record one successfully published side-pass derivation in the stage cache.
pub fn Record(
    Manager:&Hosted::Cache::Manager::Manager,

    Root:&Path,

    Kind:Kind,

    Input_Digest:&str,

    Snapshot:Option<&Store::Foundation::Family::Snapshot::Type>,

    Catalog_Surfaces:Option<&[Store::Inventory::Surface::Type]>,
) -> bool {
    let Some(Snapshot) = Snapshot else {
        return false;
    };

    let Identity = Identity(Kind, Input_Digest);

    if Kind == Kind::ExtensionCatalog {
        let Some(Family) = Family_Digest(&Kind, Snapshot) else {
            return false;
        };

        let Surfaces = Catalog_Surfaces.unwrap_or(&[]);

        let Ok(Bytes) = postcard::to_allocvec(Surfaces) else {
            return false;
        };

        let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

        let Outputs = vec![
            Hosted::Stage::Cache::Output { At:Kind.Output_At(), Digest:Family },
            Hosted::Stage::Cache::Output {
                At:Catalog_Surfaces_At.to_string(),
                Digest,
            },
        ];

        let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

        let Marker = Hosted::Stage::Cache::Marker::New(
            "Rest.Fact.SidePass",
            &Identity,
            &Output_Digest,
            Outputs,
        );

        let Bytes_For = Bytes;

        return Hosted::Stage::Cache::Record_With(
            Manager,
            Root,
            &Identity,
            &Marker,
            |Each| {
                if Each.At == Catalog_Surfaces_At {
                    Some(Bytes_For.clone())
                } else {
                    None
                }
            },
        );
    }

    let Some(Digest) = Combined_Output_Digest(&Kind, Root, Snapshot) else {
        return false;
    };

    let Outputs = vec![Hosted::Stage::Cache::Output {
        At:Kind.Output_At(),
        Digest,
    }];

    let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

    let Marker = Hosted::Stage::Cache::Marker::New(
        "Rest.Fact.SidePass",
        &Identity,
        &Output_Digest,
        Outputs,
    );

    Hosted::Stage::Cache::Record(Manager, Root, &Identity, &Marker)
}

/// Decode the cached ExtensionCatalog surfaces from a hit decision's outputs.
pub fn Cached_Surfaces(
    Manager:&Hosted::Cache::Manager::Manager,

    Outputs:&[Hosted::Stage::Cache::Output],
) -> Option<Vec<Store::Inventory::Surface::Type>> {
    let Surfaces = Outputs.iter().find(|Each| Each.At == Catalog_Surfaces_At)?;

    let Bytes = Hosted::Stage::Cache::Read_Object(Manager, &Surfaces.Digest)?;

    postcard::from_bytes(&Bytes).ok()
}
