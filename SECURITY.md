# Security policy

## Status

Havoc is unaudited test tooling. It runs only inside `cargo test` against the `soroban-sdk` test host. It does not
connect to a network, sign transactions or read keys.

A passing Havoc campaign is not evidence that a contract is safe. It shows that the invariants you wrote held for
the sequences that were generated. See the limitations in the README: authorization is usually mocked, and expired
storage is not detected.

## Reporting a vulnerability

Report privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**.
Do not open a public issue for a security problem.

Include the Havoc commit, the harness or a minimal reproduction, and what you expected. You should get a first
response within seven days.

## In scope

- Havoc reporting a pass when an invariant was violated, or classifying a trap as an expected rejection.
- Replay or shrinking producing a sequence that does not reproduce the reported failure.
- Anything that makes Havoc read files, environment variables or network resources beyond `HAVOC_SEED`,
  `HAVOC_RUNS` and `HAVOC_DEPTH`.

## Out of scope

- Bugs in contracts you test with Havoc (report those to their maintainers).
- Bugs in `soroban-sdk` or the Soroban host (report to https://github.com/stellar/rs-soroban-sdk).

## Supported versions

Only the latest commit on `main` receives fixes.
