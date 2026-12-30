use std::future::Future;

use crate::{Decision, FailMode, Quota, RateLimitError, failure_warning};

/// A keyed GCRA rate limiter.
///
/// Every check names a key, such as `otp:+84901234567` or `tenant:42`, and the [`Quota`] that key
/// gets; two quotas never share a key's state, so the same key under two quotas is two limits. A
/// denied check spends nothing.
///
/// Sealed: the memory and Redis limiters are its only implementations, so methods can be added
/// without breaking code that uses a limiter.
pub trait RateLimiter: crate::sealed::Sealed + Send + Sync {
    /// The limiter's error: [`RateLimitError`] for a bad quota or cost, plus the store's own.
    type Error: From<RateLimitError> + std::error::Error + Send + Sync + 'static;

    /// Spends `cost` units of `quota` for `key`, if the key has them.
    fn check(
        &self,
        key: &str,
        quota: &Quota,
        cost: u32,
    ) -> impl Future<Output = Result<Decision, Self::Error>> + Send;

    /// [`check`](Self::check), with a store failure settled by `fail_mode`: [`FailMode::Open`]
    /// allows the check and logs a warning, at most one a minute, [`FailMode::Closed`] returns the
    /// error. A bad quota or cost is an error either way.
    fn check_or(
        &self,
        key: &str,
        quota: &Quota,
        cost: u32,
        fail_mode: FailMode,
    ) -> impl Future<Output = Result<Decision, Self::Error>> + Send {
        async move {
            quota.validate(cost)?;

            match self.check(key, quota, cost).await {
                Err(error) if fail_mode == FailMode::Open => {
                    if failure_warning::is_due() {
                        tracing::warn!(%error, "the rate limiter failed; checks that fail open are allowed");
                    }

                    Ok(Decision::Allow {
                        remaining: 0,
                        reset_after: quota.period,
                    })
                }
                result => result,
            }
        }
    }
}
