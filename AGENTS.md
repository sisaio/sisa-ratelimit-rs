# Agent instructions

For coding agents working in this repository.

## What this is

sisa-ratelimit: Rust crates for per-key GCRA rate limiting, in memory (on governor) or shared
across instances on a Redis-family server (one Lua script per check). The [README](README.md) says
what each crate has and what is not built yet.

## Commands

Run these before you push, and check exit codes rather than piped output. The Redis tests need
Docker.

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## Hard rules

- Both limiters run the same GCRA and give the same decisions for the same checks. A change to one
  changes the other, and the Redis script reads the time only with the server's `TIME`.
- `RateLimiter` stays sealed, with an associated `Error` and methods that return
  `impl Future + Send`, as sisa-caching's `CacheStore`. No `async_trait`.
- A denied check spends nothing. A quota or cost the limiters can't honour is a
  `RateLimitError`, checked by `Quota::validate` before any state is read.
- Don't add dependencies to the library crates without asking.
- The maintainer picks public names. Use given names exactly, and propose new ones instead of
  inventing them.
- Keep code minimal, readable, and working; the smallest change that does the job wins.

## How to work

1. **Issue first.** Never open a PR without an issue.
2. **Branch** from `main` as `<type>/<issue>-<topic>`. Rebase onto `main`; never merge `main` in.
3. **Commits and the PR title** are `type(scope): summary`, with the contributor's own name as
   author and committer. Add no co-author or tool trailers, and don't mention AI tools in commits,
   PR titles, PR descriptions or GitHub comments.
4. **Show before pushing.** When asked to show or evaluate a change, present the diff for review
   before pushing.
