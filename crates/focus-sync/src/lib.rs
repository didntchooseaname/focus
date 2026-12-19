mod engine;
pub mod forge;
mod git;
mod names;

use std::path::PathBuf;

pub use engine::{
    Confirmed, Conflict, Deletions, Direction, Identity, Inspection, Kept, Options, Remote,
    Replaced, Report, Repository, Resolution, Side, Token, blob, inspect, pending_changes, probe,
    restore, sync,
};
pub use forge::Forge;
pub use names::{COPY_MARK, copy_name, device_name};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("git was not found")]
    GitMissing,
    #[error("the vault is inside the git repository {0}")]
    InsideRepository(PathBuf),
    #[error("the repository is in the middle of a {0}")]
    Unfinished(&'static str),
    #[error("another git command is running in this repository")]
    Busy,
    #[error("the repository is not on a branch")]
    Detached,
    #[error("the vault is on the branch {current}, not {wanted}")]
    OtherBranch { current: String, wanted: String },
    #[error("the server refused the credentials: {0}")]
    Auth(String),
    #[error("the repository was not found: {0}")]
    NotFound(String),
    #[error("the server could not be reached: {0}")]
    Network(String),
    #[error("the repository has changes and this device only sends")]
    RemoteAhead,
    #[error("the server refused the push: {0}")]
    PushRefused(String),
    #[error("a file changed during the sync")]
    Changed,
    #[error("{} deletions wait for a confirmation", .0.paths.len())]
    Deletions(Deletions),
    #[error("the sync was stopped")]
    Stopped,
    #[error("git {step}: {message}")]
    Git { step: String, message: String },
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;
