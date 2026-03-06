/// Trait for types that can be tracked in history
pub trait Trackable: Clone {
    /// Get a description of the difference between this state and another
    fn diff_description(&self, _other: &Self) -> String {
        "State changed".to_string()
    }
}
