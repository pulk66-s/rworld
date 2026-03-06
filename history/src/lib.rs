// Module declarations
mod error;
mod entry;
mod delta;
mod snapshot;
mod trackable;
mod action;

// Re-exports for convenient access
pub use error::{HistoryError, HistoryResult};
pub use entry::HistoryEntry;
pub use delta::History;
pub use snapshot::{Snapshot, SnapshotHistory};
pub use trackable::Trackable;
pub use action::{Action, ActionHistory};
