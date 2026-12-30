# sisa-ratelimit-rs

[![CI](https://github.com/sisaio/sisa-ratelimit-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sisaio/sisa-ratelimit-rs/actions/workflows/ci.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/sisaio/sisa-ratelimit-rs/badge)](https://scorecard.dev/viewer/?uri=github.com/sisaio/sisa-ratelimit-rs)
[![codecov](https://codecov.io/gh/sisaio/sisa-ratelimit-rs/graph/badge.svg)](https://codecov.io/gh/sisaio/sisa-ratelimit-rs)
[![crates.io](https://img.shields.io/crates/v/sisa-ratelimit.svg)](https://crates.io/crates/sisa-ratelimit)
[![docs.rs](https://img.shields.io/docsrs/sisa-ratelimit)](https://docs.rs/sisa-ratelimit)
[![MSRV](https://img.shields.io/crates/msrv/sisa-ratelimit)](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/LICENSE)

<!-- own: readme -->
Per-key rate limiting for Rust services, in memory or shared across instances through Redis.

Both limiters run GCRA: a key spends up to `burst` units at once, then gets one back every
`period / limit`. A check names the key, such as `otp:+84901234567` or `tenant:42`, the quota and a
cost, and returns `Allow { remaining, reset_after }` or `Deny { retry_after }`.

## Crates

| Crate | What it has |
| --- | --- |
| `sisa-ratelimit` | The facade: re-exports the rest behind the features `memory` and `redis` |
| `sisa-ratelimit-core` | `Quota`, `Decision`, `FailMode` and the sealed `RateLimiter` trait |
| `sisa-ratelimit-memory` | `InMemoryRateLimiter`: keyed GCRA on governor, with a sweeper for idle keys |
| `sisa-ratelimit-redis` | `RedisRateLimiter`: one Lua script per check, on the server's clock |

## Quick start

```sh
cargo add sisa-ratelimit --git https://github.com/sisaio/sisa-ratelimit-rs --features redis
```

```rust,ignore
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
<!-- end own -->

## More

- [Docs](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/docs/README.md): how the crates fit and what
  they guarantee, each crate's spec, and the decisions.
- [Roadmap](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/ROADMAP.md) and
  [changelog](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/CHANGELOG.md).
- [Contributing](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/CONTRIBUTING.md): building, testing
  and conventions.
- [Security](https://github.com/sisaio/sisa-ratelimit-rs/blob/main/SECURITY.md): reporting a vulnerability.

MIT licensed.
