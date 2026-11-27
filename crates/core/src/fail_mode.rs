/// What a check does when its store fails, such as Redis being down or slow.
///
/// Pick it per limit: protection limits fail open, so an outage of the store doesn't take the
/// service down with it; abuse-sensitive ones, such as sign-in codes, fail closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FailMode {
    /// Allow the check.
    #[default]
    Open,
    /// Return the error, so the caller denies.
    Closed,
}
