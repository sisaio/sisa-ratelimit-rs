# Security

## Reporting

Report a vulnerability privately through
[GitHub security advisories](https://github.com/sisaio/sisa-ratelimit-rs/security/advisories/new),
not in a public issue.

## Supported versions

| Version | Security fixes |
| --- | --- |
| The latest 0.x minor release | Yes, as a patch release of that minor |
| Older releases | No: upgrade to the latest minor |

## After you report

- You get a first answer within 7 days.
- We confirm the problem with you, agree on a fix, and keep the advisory private until the fixed
  release is on crates.io.
- The fix ships as a patch release, and the advisory is published with it, crediting you unless
  you'd rather not be named.

## What counts

<!-- own: counts -->
A way past a quota, such as a key or a cost that lets more through than the quota says, is a
vulnerability, and so is a key or a connection URL reaching a log, an error message or a `Debug`
output: keys often hold an email address or a phone number. What the docs say a limiter doesn't do is
not: the memory limiter counts per process, and `FailMode::Open` allows every check while the server
is down.
<!-- end own -->

## Verifying a release

Each GitHub release carries the crates' `.crate` files as crates.io serves them, checked against
a packaging of the tagged source, and a Sigstore bundle with their SLSA build provenance, made by
the release workflow.

Check a downloaded crate with the GitHub CLI:

```sh
gh attestation verify sisa-ratelimit-<version>.crate --repo sisaio/sisa-ratelimit-rs \
    --signer-workflow sisaio/sisa-ratelimit-rs/.github/workflows/release.yml
```
