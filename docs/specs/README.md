# Specs

What each crate does, written so it can be built, reviewed and tested against. One page per
crate, all with the same sections: purpose, public contract, behaviour, guarantees and limits,
errors, and formats.

<!-- own: specs -->
| Crate | Spec | Holds |
| --- | --- | --- |
| `sisa-ratelimit` | [facade.md](facade.md) | The re-exports and the features that pick the limiter |
| `sisa-ratelimit-core` | [core.md](core.md) | `Quota`, `Decision`, `FailMode` and the `RateLimiter` trait |
| `sisa-ratelimit-memory` | [memory.md](memory.md) | The limiter in the process, on governor |
| `sisa-ratelimit-redis` | [redis.md](redis.md) | The limiter on a Redis-family server |
<!-- end own -->

What spans the crates is one level up: how they fit in [Architecture](../architecture.md), and the
other pages the [docs index](../README.md) lists.

Changing what a crate does: update its page in the same PR. A new crate starts from
[templates/crate-spec.md](../templates/crate-spec.md). A choice that is hard to reverse gets an
[ADR](../adr/README.md). Planned work goes in the [roadmap](../../ROADMAP.md), not here: a spec
says what the code does, and marks what is still open as an open question.
