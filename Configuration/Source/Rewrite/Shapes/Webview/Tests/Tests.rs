//! # Rewrite::Shapes::Webview::Tests: webview rewrite tests: pre-index and element patches, anchors, backslash paths and refusals

pub mod Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied;

pub mod Backslash_Module_Path_Is_Normalised;

pub mod Element_Strips_Sandbox_And_Second_Run_Is_Satisfied;

pub mod Unowned_Module_Returns_None;

pub mod Absent_Service_Worker_Anchor_Is_Refused;

pub mod Upstream_1_152_Service_Worker_Anchors_Apply;

pub mod Absent_Sandbox_Anchor_Is_Refused;

pub mod Absent_Blob_Anchor_Is_Refused;

pub mod Absent_Csp_Anchor_Is_Refused;

pub mod Absent_Element_Sandbox_Anchor_Is_Refused;

pub mod Blob_Script_Rewrites_CDN_URLs;

pub mod Support;
