//! # Test::Rewrite::Resource::OutputFolder: output-folder rewrite tests: absent anchors, rejections and second runs

#[path = "OutputFolder/OutputFolderAnchorAbsentIsReported.rs"]
pub mod OutputFolderAnchorAbsentIsReported;

#[path = "OutputFolder/OutputFolderRejectionIsCaught.rs"]
pub mod OutputFolderRejectionIsCaught;

#[path = "OutputFolder/OutputFolderSecondRunIsAlreadyPresent.rs"]
pub mod OutputFolderSecondRunIsAlreadyPresent;
