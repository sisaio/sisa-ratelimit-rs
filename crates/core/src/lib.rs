//! The shared parts of Sisa Ratelimit: [`Quota`], [`Decision`], [`FailMode`] and the
//! [`RateLimiter`] trait every store implements.
//!
//! Applications depend on `sisa-ratelimit`, which re-exports this crate's types, or on this crate
//! and the one store crate they use. `RateLimiter` is sealed: the memory and Redis limiters are its
//! only implementations, and both run the same algorithm, GCRA, so switching stores changes
//! where the state lives, not what a quota allows.
//!
//! GCRA keeps one time per key, the theoretical arrival time (TAT) of the next request. With an
//! emission interval `T = period / limit` and a burst tolerance `tau = T * burst`, a check of
//! `cost` moves the TAT to `max(TAT, now) + T * cost`, and is allowed when the new TAT is at most
//! `tau` ahead of now. A key can spend `burst` at once, then refills one unit every `T`.

mod decision;
mod error;
mod fail_mode;
mod failure_warning;
mod quota;
mod rate_limiter;

pub use decision::Decision;
pub use error::RateLimitError;
pub use fail_mode::FailMode;
pub use quota::Quota;
pub use rate_limiter::RateLimiter;

// Public so the store crates can implement `RateLimiter`, and no crate outside this repository can.
#[doc(hidden)]
pub mod sealed {
    /// Implemented by this repository's limiters only.
    pub trait Sealed {}
}
