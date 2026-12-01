# R10.3 compatibility attempt 1 — candidate 5692 retained pin

Date: 2026-10-27. Parent base: `c373def4c2d687b207797521838badfb7b772e42`. Retained Kairos pin before the attempt: `44261eb5cf8275f132f63a3396903d116d701dbe`.

## Tests and baseline

Added `crates/careops-ed/tests/r10_reference_tests.rs` with an independent sample-statistics/normal-confidence-interval reference and a synthetic one-patient batch/export identity, cardinality, tick, status, seed, and denominator check. At the retained pin, formatting, the focused ED Parquet/spatial suite (9 tests), both R10.3 reference tests, and the full workspace suite passed. Logs are `baseline-fmt.log`, `baseline-e33.log`, `baseline-r10-reference.log`, and `baseline-workspace.log`.

## Candidate check

Candidate Kairos commit tested: `5692e6a9ee866131262d60103a84e2544dc51e4a`. Command: `cargo check --workspace` in the parent worktree with Rust/Cargo 1.99.1. Result: exit 101; compile fails at `crates/careops-ed/src/pathway.rs:269` and `:274` because `Scheduler::peek_next` is absent. Full compiler output is `candidate-check.log`.

The candidate resolution changed `Cargo.lock`; that delta was diagnostic only and was not accepted. The parent pin and lock are restored to their original values while a reviewed minimal API-compatible descendant is evaluated separately. No pin or lock update is accepted by this failed attempt.
