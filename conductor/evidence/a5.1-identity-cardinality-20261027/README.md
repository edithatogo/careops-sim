# A5.1 identity and cardinality oracles

## Result

The A5.1 test-side CC-01 oracles pass on the A44 source line. The reference
registry freezes person/episode identity, ECS handle separation, typed
relationships, cycle/duplicate rejection, independent lifetime, multiple and
operative births, deterministic stream mapping, and snapshot/restore behavior.
The contract is recorded in
[`person-episode-identity-contract-20261027.md`](../../design/person-episode-identity-contract-20261027.md).

The test module was ported from prior CareOps commit `06c5ff6` after branch
reconciliation. That commit is from the older, divergent A5/A6 source line; its
prior acceptance is not carried forward. The tests were re-run against this
checkout at base `5e87fd1a83052fc54255e9eb7e15a0314d6170c5`. This remains a
reference model in the test module, not a production identity API.

## Reviewer-agent findings and fixes

Reviewer agent `/root/a51_identity_review` examined exact candidate commit
`80022ece82d099efae47b85122b44ecc66ba43aa` and found:

- Medium: the restore fixture did not contain a birth record. The replay now
  records an operative multiple birth before serialization and checks the
  restored route, infant identities and parent links.
- Low: worker-scheduling invariance was claimed without a corresponding case.
  The contract now limits the stream assertion to insertion-order and ECS
  handle independence, which the oracle varies.

Reviewer agent `/root/a51_identity_recheck` examined exact fix commit
`5e0817cdf61b0c9412a97f6d5f89742de6b8d461` and returned no findings. The second
review confirmed the birth route, infant IDs and parent links survive restore,
and the stream claim matches the dimensions tested. Its focused test and
formatting checks passed. This receipt is now being reconciled into the plan
and task catalog.

## Scope

This closes only the A5.1 test-side contract task after exact-commit reviewer
acceptance. It does not claim a production identity registry, fetal mapping,
birthing delivery, clinical or operational validation, public API compatibility,
hosted CI, or release readiness.

## Verification

Environment: Rust `1.99.1`; Kairos pin `44261eb5cf8275f132f63a3396903d116d701dbe`.
No stochastic seed is used by these deterministic identity/cardinality cases.

| Command | Result |
| --- | --- |
| `cargo test --locked -p careops-core --test relationship_contract_tests` | Exit 0; 8 passed, 0 failed |
| `cargo fmt --all -- --check` | Exit 0 |
| `git diff --check` | Exit 0 |
| `.venv/bin/python tools/tasks.py packet-check .artifacts/packets/A5.1.relationship-oracles.json` | Exit 0; no errors |

The packet binds base `5e87fd1a83052fc54255e9eb7e15a0314d6170c5` and these
contract inputs:

- `conductor/tracks/careops_core_domain_abstractions_20261020/spec.md` —
  `070e599846f4b31e174902a31cff8fe819df1d0ba897a3a8195c366223da567c`
- `conductor/design/composition-contracts-20261020.md` —
  `4b83254e9ec17cbdd8c44790deda7bebf5893b3b46fc7f0eae2842af325d9249`

Source SHA-256 values:

- `conductor/design/person-episode-identity-contract-20261027.md` —
  `18bf0bb44a3da8dc15c16aaf585145f5fe64253f100ae79335b0acd78e2031d0`
- `crates/careops-core/tests/relationship_contract_tests.rs` —
  `120d4005bf0cb252a7cf9015e5b89621229ac74905a716233995c52bbb122e59`

The fix packet binds base `80022ece82d099efae47b85122b44ecc66ba43aa` and the
immutable A5 specification hash above. Final reviewer-agent result and commit
will be appended after the second review.
