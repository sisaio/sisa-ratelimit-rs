use std::time::Duration;

/// What a check decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// The check was allowed and its cost spent.
    Allow {
        /// The units the key can still spend at once.
        remaining: u32,
        /// How long until the key is back to its full burst.
        reset_after: Duration,
    },
    /// The check was denied, and nothing was spent.
    Deny {
        /// How long until the same check would be allowed.
        retry_after: Duration,
    },
}

impl Decision {
    /// Whether the check was allowed.
    #[must_use]
    pub const fn is_allowed(&self) -> bool {
        matches!(self, Self::Allow { .. })
    }

    /// How long to wait before trying again: zero when allowed.
    #[must_use]
    pub const fn retry_after(&self) -> Duration {
        match self {
            Self::Allow { .. } => Duration::ZERO,
            Self::Deny { retry_after } => *retry_after,
        }
    }
}
