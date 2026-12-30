# Crate: sisa-ratelimit-memory

Status: **Implemented** · Published: not yet · Label: `area:memory` · Commit scope: `memory`

## Purpose

The limiter whose state lives in the process, on [governor](https://docs.rs/governor): for protecting
one node, for tests, and where one process owns the limit.

## Public contract

| Item | For |
| --- | --- |
| `InMemoryRateLimiter::new()` | A limiter on the monotonic clock |
| `with_clock(clock)` | On another of governor's clocks, such as `FakeRelativeClock` in a test |
| `sweep()` | Drops the keys that are back at their full burst |
| `len()`, `is_empty()` | The keys held, across every quota |

Cloning is cheap and shares the state.

## Behaviour

governor fixes a limiter's quota when it builds it, so there is one governor limiter per quota, made
on the first check with it. Created inside a Tokio runtime, the limiter starts a task that sweeps
every 60 seconds and ends when the last clone is dropped. Outside a runtime, call `sweep` yourself,
or keys are never dropped.

## Guarantees and limits

[Architecture](../architecture.md#guarantees-and-limits) has the library's. Memory grows with the
keys seen between two sweeps. A key an attacker picks, such as an address in a request, is one entry
each.

## Errors

`RateLimitError`, from [core](core.md#errors).
