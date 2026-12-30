use std::time::Duration;

use crate::RateLimitError;

/// How much a key may spend: `limit` units per `period`, with up to `burst` at once.
///
/// One unit comes back every `period / limit`. `burst` is how many a key that has been idle can
/// spend at once; [`Quota::new`] and the `per_*` constructors set it to `limit`.
///
/// ```
/// use std::time::Duration;
/// use sisa_ratelimit_core::Quota;
///
/// // 60 a minute, at most 10 at once.
/// let quota = Quota::per_minute(60).with_burst(10);
/// assert_eq!(quota.emission_interval(), Duration::from_secs(1));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Quota {
    /// The units a key gets back per `period`.
    pub limit: u32,
    /// The time over which `limit` units come back.
    pub period: Duration,
    /// The units a key can spend at once.
    pub burst: u32,
}

impl Quota {
    /// `limit` units per `period`, all of them usable at once.
    #[must_use]
    pub const fn new(limit: u32, period: Duration) -> Self {
        Self {
            limit,
            period,
            burst: limit,
        }
    }

    /// `limit` units a second.
    #[must_use]
    pub const fn per_second(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(1))
    }

    /// `limit` units a minute.
    #[must_use]
    pub const fn per_minute(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(60))
    }

    /// `limit` units an hour.
    #[must_use]
    pub const fn per_hour(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(3_600))
    }

    /// `limit` units a day.
    #[must_use]
    pub const fn per_day(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(86_400))
    }

    /// The same quota with another burst.
    #[must_use]
    pub const fn with_burst(self, burst: u32) -> Self {
        Self { burst, ..self }
    }

    /// The time one unit takes to come back: `period / limit`, rounded up to the whole microseconds
    /// every limiter counts in, so none gives a unit back early.
    #[must_use]
    pub fn emission_interval(&self) -> Duration {
        let micros = self
            .period
            .as_nanos()
            .div_ceil(u128::from(self.limit.max(1)) * 1_000);
        Duration::from_micros(u64::try_from(micros).unwrap_or(u64::MAX))
    }

    /// Checks the quota and a check's cost: `limit`, `burst` and `cost` above zero, a period of at
    /// least one millisecond per unit, and a cost no larger than the burst, which could never be
    /// allowed. Every limiter calls this before it checks.
    pub fn validate(&self, cost: u32) -> Result<(), RateLimitError> {
        if self.limit == 0
            || self.burst == 0
            || self.period < Duration::from_millis(self.limit.into())
        {
            return Err(RateLimitError::InvalidQuota(*self));
        }
        if cost == 0 || cost > self.burst {
            return Err(RateLimitError::InvalidCost {
                cost,
                burst: self.burst,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructors_set_the_burst_to_the_limit() {
        let quota = Quota::per_hour(5);
        assert_eq!(quota.burst, 5);
        assert_eq!(quota.emission_interval(), Duration::from_secs(720));
        assert_eq!(quota.with_burst(1).burst, 1);
    }

    #[test]
    fn a_unit_never_comes_back_early() {
        let sixth = Quota::per_second(6).emission_interval();
        assert_eq!(sixth, Duration::from_micros(166_667));
    }

    #[test]
    fn validate_rejects_empty_quotas_and_costs_above_the_burst() {
        assert!(Quota::per_minute(0).validate(1).is_err());
        assert!(Quota::per_minute(10).with_burst(0).validate(1).is_err());
        assert!(
            Quota::new(10_000, Duration::from_secs(1))
                .validate(1)
                .is_err()
        );
        assert!(Quota::per_minute(10).validate(0).is_err());
        assert!(Quota::per_minute(10).validate(11).is_err());
        assert!(Quota::per_minute(10).validate(10).is_ok());
    }
}
