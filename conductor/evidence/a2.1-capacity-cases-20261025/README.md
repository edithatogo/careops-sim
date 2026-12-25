# A2.1 capacity and calendar oracle cases — 25 October 2026

The raw logs listed below were local run artifacts and are absent from this checkout.
Their recorded paths, results and digests are retained.

## Scope and decision

A2.1 delivers executable, synthetic acceptance cases for A2.2: neutral capability matching, physical-asset state conservation, contention on a shared staff pool, and explicit-offset calendar mapping across spring-forward and fall-back boundaries. The cases are an oracle/fixture, not proof that a production capacity or calendar API exists. A2.2 must connect real behavior to these cases.

The cases keep equipment and staffing as qualification/capacity overlays. Each physical asset has one operational state at each snapshot, while an equipment qualification or shared staff pool is not counted as another physical asset. The shared-pool fixture uses two rooms drawing from one acute-nurse pool and allows either request to win first, while requiring non-overlapping claims and eventual service for both.

The calendar fixtures are synthetic adapter outputs. They apply explicit offsets to UTC minutes and retain UTC instants across a repeated local wall minute. They do not select a timezone database, infer local rules, or define how a production adapter resolves nonexistent or ambiguous local times. Those details remain an explicit adapter contract for implementation.

## Verification

Executed in `${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks/careops-sim` at source commit `31efe0f58a50331a3d142ddbdcf3820b7432ca8d`, with Rust 1.99.1.

| Command | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a2.1-capacity-cases/target` | PASS; 290 tests passed, 0 failed/ignored, 44 suite result rows | Cargo log (`.artifacts/a2.1-capacity-cases/rust-tests.log`), SHA-256 `fc7902d2ece215bbc6211fc65952fd44f372004a94f735c410dc6368a6e04cc6` |
| `rustup run 1.99.1 cargo test --locked -p careops-core --test capacity_calendar_cases --target-dir .artifacts/a2.1-capacity-cases/target` | PASS; 4 focused oracle tests | Focused test log (`.artifacts/a2.1-capacity-cases/focused-tests.log`), SHA-256 `21067202deb8b5830031d44fb3755aae6ac176fe624020ef0e5fdecafe6dc36e` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/tests/capacity_calendar_cases.rs` | PASS | A2.1 result record |
| `git diff --check` | PASS | A2.1 result record |

The four new oracle tests passed. The first shell wrapper returned nonzero after Cargo completed because zsh treats `status` as a read-only variable; the Cargo command was rerun with a safe wrapper variable and exited 0. The final log is from that successful rerun.

## Artifacts

- [Executable oracle](../../../crates/careops-core/tests/capacity_calendar_cases.rs), SHA-256 `64b3eb0bfa1a89de2356ec7865be8a4b5e17cec37671efef63956392560363f3`
- [Synthetic fixture cases](../../../crates/careops-core/tests/fixtures/capacity_calendar_cases.json), SHA-256 `525e3a9007e0528dc381a347deba8eba30787e90591d72f82002a501ae4b813c`
- Structured command result: `.artifacts/a2.1-capacity-cases/result.json`

No production API, dependency, ED default, schema or Kairos source was changed. A2.1 is complete at the case/oracle boundary; A2.2 implementation and A2 phase review remain open.
