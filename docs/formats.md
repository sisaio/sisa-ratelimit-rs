# Formats

What the Redis limiter keeps on the server, for another language that shares a limit. The memory
limiter keeps nothing outside its process.

| Part | Form |
| --- | --- |
| Key | `{prefix}:{key}:{limit}/{period_ns}/{burst}`, the period in nanoseconds, such as `app:tenant:42:60/60000000000/10` |
| Value | The key's TAT, a whole number of microseconds since 1970 on the server's clock, as decimal text |
| Expiry | When the key is back at its full burst, rounded up to a millisecond |

A key that isn't there is at its full burst. Take part with the
[script](../crates/redis/src/gcra.lua) itself: read, decision and write must be one step on the
server. Its arguments are the emission interval in microseconds, the burst and the cost. It returns
`{1, remaining, reset_after}` or `{0, retry_after}`, in microseconds.

On Redis Cluster each check touches one key, so any key works.
