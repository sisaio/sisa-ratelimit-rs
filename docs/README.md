# sisa-ratelimit docs

<!-- own: intro -->
sisa-ratelimit limits how often a key, such as an address or a tenant, may do something. Code checks
through one trait, `RateLimiter`, so where the count lives is one line. Add the `sisa-ratelimit`
crate with the feature of the limiter you use; none is on by default.

| Limiter | Feature | Where the state lives | Use it for |
| --- | --- | --- | --- |
| `InMemoryRateLimiter` | `memory` | This process | Protecting one node, and tests |
| `RedisRateLimiter` | `redis` | A Redis-family server | Limits that hold across every instance |
<!-- end own -->

## Layout

<!-- own: layout -->
```text
docs/
├── README.md         this page: the index and the words used everywhere
├── architecture.md   how the crates fit: the crate map, the algorithm, the guarantees, the rules
├── formats.md        the Redis key and what it holds
├── specs/            what each crate does: one page per crate
├── adr/              architecture decision records: why it is this way
└── templates/        the crate spec and the flow; the ADR template is in adr/
```
<!-- end own -->

At the repository root: [ROADMAP.md](../ROADMAP.md) for what comes next,
[CHANGELOG.md](../CHANGELOG.md) for what shipped, [CONTRIBUTING.md](../CONTRIBUTING.md) for the
checks, code style and Git rules, [SECURITY.md](../SECURITY.md), and [AGENTS.md](../AGENTS.md) for
coding agents. What each type does for users is in its Rust docs, not here.

## Where to start

<!-- own: start -->
| You want to | Read |
| --- | --- |
| See how the parts fit and what a limit promises | [architecture.md](architecture.md) |
| Change or use one crate | Its page in [specs/](specs/README.md) |
| Share a limit with another language | [formats.md](formats.md) |
| Know why something was chosen, before proposing another way | [adr/](adr/README.md) |
| Know what's next | [ROADMAP.md](../ROADMAP.md) |
| Contribute, commit, release | [CONTRIBUTING.md](../CONTRIBUTING.md) |
<!-- end own -->

## Words used everywhere

<!-- own: words -->
| Word | Meaning |
| --- | --- |
| **Key** | Who or what a limit counts, such as `otp:+84901234567` or `tenant:42` |
| **Quota** | What a key may spend: `limit` units per `period`, with up to `burst` at once |
| **Cost** | The units one check spends, 1 for most |
| **Check** | One call that spends a cost of a quota for a key, or is denied and spends nothing |
| **Emission interval** | The time one unit takes to come back, `period / limit` |
| **TAT** | The theoretical arrival time, the one number kept per key: when it is back at its full burst |
| **Fail mode** | What a check does when the server fails: allow (`Open`) or return the error (`Closed`) |
<!-- end own -->

## How docs grow

Docs change in the same PR as the code they describe.

1. **A change to what a crate does:** update its page in [specs/](specs/README.md), and the diagram
   of a flow whose step changes.
2. **A change to a data format, a setting, a metric or anything else users match on:** update the
   page that lists it. It is part of the public API, so the change is breaking.
3. **A new crate:** copy [templates/crate-spec.md](templates/crate-spec.md) to
   `specs/<crate>.md`, and add it to the [specs index](specs/README.md) and the crate map in
   [architecture.md](architecture.md).
4. **A new flow across crates:** describe it in the shape of
   [templates/flow-spec.md](templates/flow-spec.md), in `flows.md`.
5. **A choice that is hard to reverse, or that changes a rule or a dependency:** write an
   [ADR](adr/README.md). An accepted ADR is never rewritten; a new one supersedes it.

A spec's `Status` moves from Draft to Accepted to Implemented.
