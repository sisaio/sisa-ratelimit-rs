# Architecture

How the crates fit together: the crate map, the algorithm both limiters run, what a limit promises,
what happens when the server fails, and the rules that hold the design together. What each crate does
is in its [spec](specs/README.md), and what a key looks like on the server in
[Formats](formats.md).

## Crates

```mermaid
flowchart TD
    facade[sisa-ratelimit] --> memory[sisa-ratelimit-memory]
    facade --> redis[sisa-ratelimit-redis]
    memory --> core[sisa-ratelimit-core]
    redis --> core
```

An application adds `sisa-ratelimit`, which re-exports the rest, with one feature per limiter. The
core has `Quota`, `Decision`, `FailMode` and the `RateLimiter` trait; the memory limiter runs in the
process, on governor; the Redis one runs one Lua script per check.

## The algorithm

Both limiters run GCRA. It keeps one time per key, the theoretical arrival time (TAT): when the key
is back at its full burst. With an emission interval of `period / limit`, rounded up to a
microsecond, a check:

1. Takes the later of the TAT and now, and adds the interval once for each unit of its cost.
2. Is allowed when that is at most `interval × burst` ahead of now. The new TAT is kept, and the
   decision says how many units are left.
3. Is denied otherwise. Nothing is written, and the decision says how long until the same check would
   be allowed.

So a key that has been idle spends its burst at once, then gets one unit back every interval. There
is no window that starts over, where a key could spend twice its limit around the turn.

## Guarantees and limits

- **At most the quota.** Over any stretch of time a key spends at most its burst plus one unit for
  each interval that passed.
- **A denied check spends nothing.** A caller that keeps trying isn't pushed back further.
- **Two quotas never share a count.** The same key under two quotas is two limits, so a key starts
  with its full burst under a quota it hasn't met.
- **One count across instances, on Redis.** Every check is one script, which the server runs in one
  step, on the server's clock: clock skew between instances changes nothing.
- **One count per limiter, in memory.** Its clones share it, so a process builds one; N instances let
  through N times the quota.
- **A Redis count can be lost.** A failover before the key reached the replica, or an eviction, gives
  the key its full burst again.

## Failures

| Failure | `FailMode::Open` | `FailMode::Closed` |
| --- | --- | --- |
| The server is down, or doesn't answer within the timeout, 50 ms by default | The check is allowed, and a warning is logged at most once a minute per process | The error is returned, and the caller denies |
| A quota or a cost that can't work | An error | An error |

Pick it per limit. A limit that protects the service fails open, so an outage of the server doesn't
take the service down with it; one that guards against abuse, such as sign-in codes, fails closed.
`check` alone returns every error.

## Rules that hold the design together

1. **Both limiters decide alike.** Switching changes where the state lives, not what a quota allows.
2. **The Redis script is the only reader and writer of a key,** it reads the time with the server's
   `TIME`, and it counts in whole microseconds, which Lua's numbers hold exactly.
3. **`RateLimiter` is sealed:** only the crates here implement it, through a module that the API docs
   hide, so a method can be added without breaking anyone who uses it as documented.
4. **A quota is checked before any state is read,** by `Quota::validate`.
5. **A key never reaches a log, an error or `Debug`,** since it often holds an email address or a
   phone number.
