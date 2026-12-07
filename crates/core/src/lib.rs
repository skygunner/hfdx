//! Shared core for hfdx.

mod aria2;
pub mod display;
pub mod integrity;
pub mod locale;
pub mod logging;
pub mod notification;
pub mod repository;
pub mod selection;
pub mod storage;
pub mod task;

pub use aria2::{ProbeError, ProbeReceipt, ShutdownReceipt, StopKind, run_aria2_probe};
pub use repository::{
    Bytes, CatalogEntry, CatalogId, CatalogPage, CatalogRequest, CommitId, ContentHash,
    DownloadUrl, Endpoint, EntryId, HashAlgorithm, NetworkAccess, ProxyAddress, ProxySpec, RepoId,
    RepoKind, RepoPath, RepositoryClient, RepositoryError, RepositoryRequest, RepositorySpec,
    Revision, Token, parse_repository,
};
pub use selection::{
    Catalog, CatalogState, FrozenSelection, Selection, SelectionChange, SelectionError,
    SelectionSummary, SelectionView,
};
pub use storage::{
    DownloadOptions, FailureKind, FileFailure, Language, RecentTask, Settings, SettingsPaths,
    StorageError, TaskFile, TaskId, TaskRecord, TaskState, Theme, VerificationStatus,
};

pub mod profiles;

pub mod updates;
pub mod version;

/// Serializes tests that launch a real aria2 engine inside this test binary.
///
/// Engine launch reserves an ephemeral RPC port by binding `:0`, dropping the
/// listener, then letting aria2 bind that same port. Concurrent launches can
/// steal the released port (TOCTOU), and real transfers add timing-sensitive
/// assertions; under parallel load this made the session tests flaky. Holding
/// this gate for the whole test keeps one real-engine test running at a time,
/// matching the serial rerun that is known green. Pure-logic tests still run
/// in parallel.
#[cfg(test)]
pub(crate) static ENGINE_SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
