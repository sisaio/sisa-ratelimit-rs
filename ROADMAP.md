# Roadmap

What shipped is in the [changelog](CHANGELOG.md). The issues and their milestones show the work in
progress. Each milestone is a release, and the milestones on GitHub come from
[.github/milestones.yml](.github/milestones.yml).

| Milestone | Status | Goal |
| --- | --- | --- |
| 0.1.0 | Next | First release on crates.io: GCRA limiters in memory and on Redis behind one trait. It is built; the release is what is left |
| 0.2.0 | Planned | Picked from the list below, as users ask for it |

## Later

Ideas that wait until users ask for them:

- A tower layer with `RateLimit` and `Retry-After` headers.
- Metrics: checks by decision, and failures of the server.
- Limiters of how much runs at once.
- Quotas read from configuration, and quotas per plan.
- A limiter in memory in front of the Redis one, for hot keys.
