use thiserror::Error;

/// Errors that can occur when working with history
#[derive(Debug, Error)]
pub enum HistoryError {
    #[error("No history available to undo")]
    NoHistoryToUndo,
    
    #[error("No history available to redo")]
    NoHistoryToRedo,
    
    #[error("History limit reached")]
    HistoryLimitReached,
    
    #[error("Invalid state")]
    InvalidState,
}

pub type HistoryResult<T> = Result<T, HistoryError>;
