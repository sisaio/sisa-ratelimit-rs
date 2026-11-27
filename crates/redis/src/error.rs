use std::time::Duration;

use sisa_ratelimit_core::RateLimitError;

/// A failed check on the Redis limiter.
#[derive(Debug, thiserror::Error)]
pub enum RedisRateLimitError {
    /// A bad quota or cost, refused before Redis is called.
    #[error(transparent)]
    RateLimit(#[from] RateLimitError),
    /// The server or the connection failed.
    #[error("redis failed: {0}")]
    Redis(#[from] redis::RedisError),
    /// The check took longer than the limiter's timeout.
    #[error("redis did not answer within {0:?}")]
    Timeout(Duration),
}
