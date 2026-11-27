//! The shared limiter of Sisa Ratelimit: GCRA on a Redis-family server (Redis, Valkey), so every
//! instance of a service spends from the same quota.
//!
//! Each check is one Lua script that reads the key's theoretical arrival time, decides, and
//! writes it back with an expiry, so the key is gone once it is back at its full burst. The
//! script reads the time with the server's `TIME`, so clock skew between instances can't change a
//! limit. A check that takes longer than the timeout (50 ms unless set) fails with
//! [`RedisRateLimitError::Timeout`]; [`RateLimiter::check_or`] decides what a failure means.
//!
//! ```no_run
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use sisa_ratelimit_core::{FailMode, Quota, RateLimiter};
//! use sisa_ratelimit_redis::{RedisRateLimiter, redis};
//!
//! let client = redis::Client::open("redis://127.0.0.1:6379")?;
//! let limiter = RedisRateLimiter::new(client.get_connection_manager().await?, "app");
//!
//! let decision = limiter
//!     .check_or("otp:+84901234567", &Quota::per_hour(5), 1, FailMode::Closed)
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! On Redis Cluster each check touches one key, so any key works; put a hash tag in it, such as
//! `{tenant:42}:export`, only to keep related keys on one node.
//!
//! [`RateLimiter::check_or`]: sisa_ratelimit_core::RateLimiter::check_or

mod error;
mod limiter;

pub use error::RedisRateLimitError;
pub use limiter::RedisRateLimiter;
pub use redis;
