//! # Test::Rewrite::Resource::Worker: worker rewrite tests: browser URIs, worker entries, non-worker paths and second runs

#[path = "Worker/NonWorkerURLIsAbsent.rs"]
pub mod NonWorkerURLIsAbsent;

#[path = "Worker/BrowserURIWorkerDescriptorBecomesAnAbsoluteURL.rs"]
pub mod BrowserURIWorkerDescriptorBecomesAnAbsoluteURL;

#[path = "Worker/BrowserURIBoundIframePathBecomesAnAbsoluteURL.rs"]
pub mod BrowserURIBoundIframePathBecomesAnAbsoluteURL;

#[path = "Worker/BrowserURINonWorkerPathIsAbsent.rs"]
pub mod BrowserURINonWorkerPathIsAbsent;

#[path = "Worker/LowerCaseWorkerMainEntryBecomesAnAbsoluteURL.rs"]
pub mod LowerCaseWorkerMainEntryBecomesAnAbsoluteURL;

#[path = "Worker/SecondWorkerRunIsAlreadyPresent.rs"]
pub mod SecondWorkerRunIsAlreadyPresent;

#[path = "Worker/StaticTemplateWorkerEntryBecomesAnAbsoluteURL.rs"]
pub mod StaticTemplateWorkerEntryBecomesAnAbsoluteURL;

#[path = "Worker/WorkerEntryBecomesAnAbsoluteURL.rs"]
pub mod WorkerEntryBecomesAnAbsoluteURL;

#[path = "Worker/WorkerEntryInStagingTreeGetsTreeRelativeURL.rs"]
pub mod WorkerEntryInStagingTreeGetsTreeRelativeURL;
