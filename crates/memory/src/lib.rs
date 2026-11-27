//! The in-process limiter of Sisa Ratelimit: keyed GCRA on
//! [governor](https://docs.rs/governor), with a sweeper that drops idle keys.
//!
//! Its state lives in this process, so each replica of a service has its own: N replicas let
//! through N times a quota. Use it to protect one node, in tests, and where one process owns the
//! limit; use the Redis limiter for limits that must hold across replicas.
//!
//! ```
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use sisa_ratelimit_core::{Quota, RateLimiter};
//! use sisa_ratelimit_memory::InMemoryRateLimiter;
//!
//! let limiter = InMemoryRateLimiter::new();
//! let quota = Quota::per_hour(5);
//!
//! assert!(limiter.check("otp:+84901234567", &quota, 1).await?.is_allowed());
//! # Ok(())
//! # }
//! ```

mod limiter;

pub use limiter::InMemoryRateLimiter;
