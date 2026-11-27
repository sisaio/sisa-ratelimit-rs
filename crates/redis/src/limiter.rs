use std::{fmt, sync::LazyLock, time::Duration};

use redis::{Script, aio::ConnectionLike, aio::ConnectionManager};
use sisa_ratelimit_core::{Decision, Quota, RateLimiter};

use crate::RedisRateLimitError;

/// The GCRA check, loaded once per server and then run by its hash.
static GCRA: LazyLock<Script> = LazyLock::new(|| Script::new(include_str!("gcra.lua")));

/// The longest a check waits for Redis unless [`RedisRateLimiter::with_timeout`] says otherwise.
const DEFAULT_TIMEOUT: Duration = Duration::from_millis(50);

/// A keyed GCRA limiter on a Redis-family server, shared by every instance that uses the same
/// server and prefix.
///
/// It runs on a connection the application opens, such as a `ConnectionManager` (the default) or
/// a cluster connection, so TLS, Sentinel and reconnects are the connection's. A key is stored as
/// `{prefix}:{key}:{limit}/{period_ms}/{burst}`, so the same key under two quotas is two limits,
/// as on the memory limiter.
///
/// Cloning is cheap when the connection's is.
#[derive(Clone)]
pub struct RedisRateLimiter<Conn = ConnectionManager> {
    connection: Conn,
    prefix: String,
    timeout: Duration,
}

impl<Conn> fmt::Debug for RedisRateLimiter<Conn> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RedisRateLimiter")
            .field("prefix", &self.prefix)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl<Conn> RedisRateLimiter<Conn>
where
    Conn: ConnectionLike + Clone + Send + Sync + 'static,
{
    /// A limiter on `connection`, with its keys under `prefix`, such as the application's name.
    pub fn new(connection: Conn, prefix: impl Into<String>) -> Self {
        Self {
            connection,
            prefix: prefix.into(),
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// The same limiter with another timeout per check.
    #[must_use]
    pub fn with_timeout(self, timeout: Duration) -> Self {
        Self { timeout, ..self }
    }

    fn redis_key(&self, key: &str, quota: &Quota) -> String {
        format!(
            "{}:{key}:{}/{}/{}",
            self.prefix,
            quota.limit,
            quota.period.as_millis(),
            quota.burst
        )
    }
}

impl<Conn> sisa_ratelimit_core::sealed::Sealed for RedisRateLimiter<Conn> {}

impl<Conn> RateLimiter for RedisRateLimiter<Conn>
where
    Conn: ConnectionLike + Clone + Send + Sync + 'static,
{
    type Error = RedisRateLimitError;

    async fn check(&self, key: &str, quota: &Quota, cost: u32) -> Result<Decision, Self::Error> {
        quota.validate(cost)?;
        let mut connection = self.connection.clone();
        let mut invocation = GCRA.key(self.redis_key(key, quota));
        invocation
            .arg(u64::try_from(quota.period.as_millis()).unwrap_or(u64::MAX))
            .arg(quota.limit)
            .arg(quota.burst)
            .arg(cost);
        let reply: Vec<u64> =
            tokio::time::timeout(self.timeout, invocation.invoke_async(&mut connection))
                .await
                .map_err(|_| RedisRateLimitError::Timeout(self.timeout))??;
        Ok(match reply.as_slice() {
            [1, remaining, reset_after] => Decision::Allow {
                remaining: u32::try_from(*remaining).unwrap_or(u32::MAX),
                reset_after: Duration::from_millis(*reset_after),
            },
            [_, retry_after, ..] => Decision::Deny {
                retry_after: Duration::from_millis(*retry_after),
            },
            _ => {
                return Err(RedisRateLimitError::Redis(redis::RedisError::from((
                    redis::ErrorKind::UnexpectedReturnType,
                    "the GCRA script returned an unexpected reply",
                ))));
            }
        })
    }
}
