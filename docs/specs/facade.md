# Crate: sisa-ratelimit

Status: **Implemented** · Published: not yet · Label: `area:facade` · Commit scope: `facade`

## Purpose

The crate applications depend on. It re-exports the core and the limiter behind each feature, and
holds no code of its own.

## Public contract

| Feature | Adds |
| --- | --- |
| (always) | `Quota`, `Decision`, `FailMode`, `RateLimiter` and `RateLimitError`, from [core](core.md) |
| `memory` | `InMemoryRateLimiter` ([memory](memory.md)) |
| `redis` | `RedisRateLimiter`, `RedisRateLimitError` and the `redis` crate it runs on ([redis](redis.md)) |

No feature is on by default.

## Guarantees and limits

[Architecture](../architecture.md#guarantees-and-limits) has the library's.
