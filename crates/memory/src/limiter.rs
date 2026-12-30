use std::{
    collections::HashMap,
    num::NonZeroU32,
    sync::{Arc, Mutex, PoisonError, Weak},
    time::Duration,
};

use governor::{
    clock::{Clock, DefaultClock},
    middleware::StateInformationMiddleware,
    state::keyed::DashMapStateStore,
};
use sisa_ratelimit_core::{Decision, Quota, RateLimitError, RateLimiter};

/// How often the sweeper drops idle keys.
const SWEEP_EVERY: Duration = Duration::from_secs(60);

type KeyedLimiter<C> =
    governor::RateLimiter<String, DashMapStateStore<String>, C, StateInformationMiddleware>;

/// A keyed GCRA limiter in this process, on governor.
///
/// governor fixes a limiter's quota when it builds it, so this keeps one governor limiter per
/// quota, made on the first check with that quota. Created inside a Tokio runtime, it starts a
/// task that every 60 seconds drops keys back at their full burst, which behave as new keys, and
/// limiters left with no keys; the task ends when the last clone of the limiter is dropped.
/// Outside a runtime, call [`sweep`](Self::sweep) yourself.
///
/// Cloning is cheap and shares the state.
#[derive(Debug, Clone)]
pub struct InMemoryRateLimiter<C: Clock = DefaultClock> {
    inner: Arc<Inner<C>>,
}

#[derive(Debug)]
struct Inner<C: Clock> {
    clock: C,
    limiters: Mutex<HashMap<Quota, Arc<KeyedLimiter<C>>>>,
}

impl InMemoryRateLimiter {
    /// A limiter on the monotonic clock.
    #[must_use]
    pub fn new() -> Self {
        Self::with_clock(DefaultClock::default())
    }
}

impl Default for InMemoryRateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl<C> InMemoryRateLimiter<C>
where
    C: Clock + Clone + Send + Sync + 'static,
{
    /// A limiter on another clock, such as governor's `FakeRelativeClock` in tests.
    #[must_use]
    pub fn with_clock(clock: C) -> Self {
        let inner = Arc::new(Inner {
            clock,
            limiters: Mutex::default(),
        });
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(sweep_while_alive(Arc::downgrade(&inner)));
        }
        Self { inner }
    }

    /// Drops the keys that are back at their full burst, and the limiters left with none.
    pub fn sweep(&self) {
        self.inner.sweep();
    }

    /// The number of keys held, across all quotas.
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .values()
            .map(|limiter| limiter.len())
            .sum()
    }

    /// Whether no key is held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<C: Clock + Clone> Inner<C> {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<Quota, Arc<KeyedLimiter<C>>>> {
        // The map holds no invariant a panic could break halfway.
        self.limiters.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn limiter(&self, quota: &Quota) -> Arc<KeyedLimiter<C>> {
        let mut limiters = self.lock();
        let limiter = limiters.entry(*quota).or_insert_with(|| {
            // `Quota::validate` has checked both, so neither fallback is reached.
            let burst = NonZeroU32::new(quota.burst).unwrap_or(NonZeroU32::MIN);
            let governor_quota = governor::Quota::with_period(quota.emission_interval())
                .unwrap_or_else(|| governor::Quota::per_second(NonZeroU32::MAX))
                .allow_burst(burst);
            Arc::new(
                governor::RateLimiter::dashmap_with_clock(governor_quota, self.clock.clone())
                    .with_middleware::<StateInformationMiddleware>(),
            )
        });
        Arc::clone(limiter)
    }

    fn sweep(&self) {
        // Walking every key takes a while, and every check needs the map, so its lock isn't held
        // meanwhile.
        let limiters: Vec<_> = self.lock().values().cloned().collect();

        for limiter in limiters {
            limiter.retain_recent();
            limiter.shrink_to_fit();
        }

        // Under the map's lock no check can take a new reference, so a limiter that nobody holds
        // and that has no keys can go.
        self.lock()
            .retain(|_, limiter| !limiter.is_empty() || Arc::strong_count(limiter) > 1);
    }
}

async fn sweep_while_alive<C: Clock + Clone>(inner: Weak<Inner<C>>) {
    let mut every = tokio::time::interval(SWEEP_EVERY);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    every.tick().await;
    loop {
        every.tick().await;
        let Some(inner) = inner.upgrade() else { return };
        inner.sweep();
    }
}

impl<C: Clock> sisa_ratelimit_core::sealed::Sealed for InMemoryRateLimiter<C> {}

impl<C> RateLimiter for InMemoryRateLimiter<C>
where
    C: Clock + Clone + Send + Sync + 'static,
{
    type Error = RateLimitError;

    async fn check(&self, key: &str, quota: &Quota, cost: u32) -> Result<Decision, Self::Error> {
        quota.validate(cost)?;
        let invalid_cost = || RateLimitError::InvalidCost {
            cost,
            burst: quota.burst,
        };
        let cells = NonZeroU32::new(cost).ok_or_else(invalid_cost)?;
        let limiter = self.inner.limiter(quota);
        match limiter.check_key_n(&key.to_owned(), cells) {
            Ok(Ok(snapshot)) => {
                let remaining = snapshot.remaining_burst_capacity().min(quota.burst);
                Ok(Decision::Allow {
                    remaining,
                    reset_after: quota.emission_interval() * (quota.burst - remaining),
                })
            }
            Ok(Err(not_until)) => Ok(Decision::Deny {
                retry_after: not_until.wait_time_from(self.inner.clock.now()),
            }),
            Err(_) => Err(invalid_cost()),
        }
    }
}

#[cfg(test)]
mod tests {
    use governor::clock::FakeRelativeClock;

    use super::*;

    fn limiter() -> (InMemoryRateLimiter<FakeRelativeClock>, FakeRelativeClock) {
        let clock = FakeRelativeClock::default();
        (InMemoryRateLimiter::with_clock(clock.clone()), clock)
    }

    #[tokio::test]
    async fn the_burst_goes_at_once_then_one_unit_per_interval() {
        let (limiter, clock) = limiter();
        let quota = Quota::per_minute(3);

        for remaining in [2, 1, 0] {
            let decision = limiter.check("key", &quota, 1).await.unwrap();
            assert!(
                matches!(decision, Decision::Allow { remaining: left, .. } if left == remaining)
            );
        }
        let denied = limiter.check("key", &quota, 1).await.unwrap();
        assert_eq!(denied.retry_after(), Duration::from_secs(20));

        clock.advance(Duration::from_secs(20));
        assert!(limiter.check("key", &quota, 1).await.unwrap().is_allowed());
        assert!(!limiter.check("key", &quota, 1).await.unwrap().is_allowed());
    }

    #[tokio::test]
    async fn keys_and_quotas_are_separate() {
        let (limiter, _clock) = limiter();
        let quota = Quota::per_hour(1);

        assert!(
            limiter
                .check("first", &quota, 1)
                .await
                .unwrap()
                .is_allowed()
        );
        assert!(
            limiter
                .check("second", &quota, 1)
                .await
                .unwrap()
                .is_allowed()
        );
        assert!(
            !limiter
                .check("first", &quota, 1)
                .await
                .unwrap()
                .is_allowed()
        );
        let other = Quota::per_hour(2);
        assert!(
            limiter
                .check("first", &other, 1)
                .await
                .unwrap()
                .is_allowed()
        );
    }

    #[tokio::test]
    async fn a_cost_spends_that_many_units_and_a_denial_spends_none() {
        let (limiter, _clock) = limiter();
        let quota = Quota::per_minute(10);

        let decision = limiter.check("key", &quota, 7).await.unwrap();
        assert!(matches!(decision, Decision::Allow { remaining: 3, .. }));
        assert!(!limiter.check("key", &quota, 4).await.unwrap().is_allowed());
        assert!(limiter.check("key", &quota, 3).await.unwrap().is_allowed());
        assert!(limiter.check("key", &quota, 11).await.is_err());
    }

    #[tokio::test]
    async fn sweep_drops_keys_back_at_full_burst() {
        let (limiter, clock) = limiter();
        let quota = Quota::per_second(2);
        limiter.check("key", &quota, 1).await.unwrap();
        assert_eq!(limiter.len(), 1);

        limiter.sweep();
        assert_eq!(limiter.len(), 1);
        clock.advance(Duration::from_secs(2));
        limiter.sweep();
        assert!(limiter.is_empty());
        assert!(limiter.inner.lock().is_empty());
    }
}
