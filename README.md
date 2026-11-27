# sisa-ratelimit-rs

Per-key rate limiting for Rust services, in memory or shared across instances through Redis.

Both limiters run GCRA: a key spends up to `burst` units at once, then gets one back every
`period / limit`. A check names the key, such as `otp:+84901234567` or `tenant:42`, the quota and a
cost, and returns `Allow { remaining, reset_after }` or `Deny { retry_after }`.

| Crate | What it has |
| --- | --- |
| `sisa-ratelimit` | The facade: re-exports the rest behind the features `memory` and `redis` |
| `sisa-ratelimit-core` | `Quota`, `Decision`, `FailMode` and the sealed `RateLimiter` trait |
| `sisa-ratelimit-memory` | `InMemoryRateLimiter`: keyed GCRA on governor, with a sweeper for idle keys |
| `sisa-ratelimit-redis` | `RedisRateLimiter`: one Lua script per check, on the server's clock |

```rust
use sisa_ratelimit::{Decision, FailMode, Quota, RateLimiter, RedisRateLimiter, redis};

let client = redis::Client::open("redis://127.0.0.1:6379")?;
let limiter = RedisRateLimiter::new(client.get_connection_manager().await?, "app");

match limiter.check_or("otp:ada@example.com", &Quota::per_hour(5), 1, FailMode::Closed).await? {
    Decision::Allow { remaining, .. } => { /* send the code */ }
    Decision::Deny { retry_after } => { /* 429 with Retry-After */ }
}
```

`FailMode` decides what a failing store means for each limit: `Open` allows the check, so a Redis
outage doesn't take the service down; `Closed` returns the error, for abuse-sensitive limits such as
sign-in codes.

The memory limiter keeps its state in the process, so N replicas let through N times a quota; use
Redis for limits that must hold across replicas.

## Not yet

A tower layer with `RateLimit` and `Retry-After` headers, concurrency limiters, policies from
configuration, plan quotas, a layered limiter for hot keys, and metrics.

## License

MIT
