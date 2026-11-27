//! Per-key rate limiting for Rust services: GCRA in this process, or shared by every instance
//! through a Redis-family server. Both limiters have the same call, [`RateLimiter::check`], and the
//! same algorithm, so switching changes where the state lives, not what a quota allows.
//!
//! No limiter is on by default; turn on the ones you use:
//!
//! | Feature | Adds |
//! | --- | --- |
//! | `memory` | `InMemoryRateLimiter`, on governor |
//! | `redis` | `RedisRateLimiter`, and the `redis` crate it runs on |
//!
//! ```
//! # #[cfg(feature = "memory")]
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use sisa_ratelimit::{Decision, FailMode, InMemoryRateLimiter, Quota, RateLimiter};
//!
//! let limiter = InMemoryRateLimiter::new();
//! // 5 sign-in codes an hour per address; a failing store denies.
//! let quota = Quota::per_hour(5);
//!
//! match limiter.check_or("otp:ada@example.com", &quota, 1, FailMode::Closed).await? {
//!     Decision::Allow { remaining, .. } => assert_eq!(remaining, 4),
//!     Decision::Deny { retry_after } => panic!("denied for {retry_after:?}"),
//! }
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "memory"))]
//! # fn main() {}
//! ```
//!
//! Each part is also its own crate (`sisa-ratelimit-core`, `-memory`, `-redis`), whose docs cover
//! the details. `RateLimiter` is sealed, so these limiters are its only implementations.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub use sisa_ratelimit_core::{Decision, FailMode, Quota, RateLimitError, RateLimiter};

#[cfg(feature = "memory")]
pub use sisa_ratelimit_memory::InMemoryRateLimiter;

#[cfg(feature = "redis")]
pub use sisa_ratelimit_redis::{RedisRateLimitError, RedisRateLimiter, redis};
