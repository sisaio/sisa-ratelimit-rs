# Crate: sisa-ratelimit-core

Status: **Implemented** · Published: not yet · Label: `area:core` · Commit scope: `core`

## Purpose

What both limiters share: the quota, the decision, what a failure means, and the trait. It holds no
state and talks to no server.

## Public contract

| Item | For |
| --- | --- |
| `Quota` | `limit` units per `period`, one at a time every `period / limit`, rounded up to a microsecond, with up to `burst` at once. `new`, `per_second`, `per_minute`, `per_hour` and `per_day` set the burst to the limit; `with_burst` changes it |
| `Quota::validate(cost)` | Refuses a quota or a cost no limiter can honour |
| `Decision` | `Allow { remaining, reset_after }` or `Deny { retry_after }` |
| `RateLimiter` | `check(key, quota, cost)`, and `check_or(key, quota, cost, fail_mode)`, which settles a failure of the server. Sealed |
| `FailMode` | `Open`, the default, or `Closed` |

## Behaviour

`check_or` validates first, so a bad quota or cost is an error in both modes. When the check then
fails under `Open`, it returns `Allow` with nothing remaining and `reset_after` the quota's period,
and logs `the rate limiter failed; checks that fail open are allowed` with the error, at most once a
minute per process.

## Guarantees and limits

[Architecture](../architecture.md#guarantees-and-limits) has the library's. A unit takes at least a
millisecond to come back, so a quota gives back at most 1,000 units a second, after its burst.

## Errors

| Variant | When |
| --- | --- |
| `RateLimitError::InvalidQuota` | A zero `limit` or `burst`, or more than one unit per millisecond |
| `RateLimitError::InvalidCost` | A cost of zero, or above the burst |
