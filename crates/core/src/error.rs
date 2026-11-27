use crate::Quota;

/// A check the limiters refuse before they look at any state.
#[derive(Debug, thiserror::Error)]
pub enum RateLimitError {
    /// A quota with a zero limit or burst, or more than one unit per millisecond.
    #[error(
        "invalid quota {0:?}: limit and burst must be above zero, and at most one unit per millisecond"
    )]
    InvalidQuota(Quota),
    /// A cost of zero, or above the burst, which no check could ever be allowed.
    #[error("invalid cost {cost}: it must be between 1 and the burst, {burst}")]
    InvalidCost {
        /// The cost asked for.
        cost: u32,
        /// The quota's burst.
        burst: u32,
    },
}
