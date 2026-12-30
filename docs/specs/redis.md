# Crate: sisa-ratelimit-redis

Status: **Implemented** · Published: not yet · Label: `area:redis` · Commit scope: `redis`

## Purpose

The limiter every instance shares, on a Redis-family server.

## Public contract

| Item | For |
| --- | --- |
| `RedisRateLimiter::new(connection, prefix)` | A limiter on a connection the application opens: a `ConnectionManager` by default, or any other redis-rs connection that clones, such as a cluster's. TLS, Sentinel and reconnects are the connection's |
| `with_timeout(timeout)` | How long a check waits, 50 ms by default |
| `redis` | The redis-rs crate it is built on, re-exported |

## Behaviour

A check is one [script](../formats.md), sent by its hash and loaded again on a server that doesn't
have it. A check whose caller stops waiting, or that times out, may still have spent its cost.

The server needs Lua scripts, `TIME`, `GET` and `SET` with `PX`. CI runs the tests on Redis 8, Redis
7.4 and Valkey 8.

## Guarantees and limits

[Architecture](../architecture.md#guarantees-and-limits) has the library's. A key expires when it is
back at its full burst, so idle keys take no memory. On a server that evicts keys, a limit can start
over early.

## Errors

| Variant | When |
| --- | --- |
| `RedisRateLimitError::RateLimit` | A bad quota or cost, refused before the server is called |
| `RedisRateLimitError::Redis` | The server or the connection failed |
| `RedisRateLimitError::Timeout` | The check took longer than the timeout |

## Formats

[The key and its value](../formats.md).
