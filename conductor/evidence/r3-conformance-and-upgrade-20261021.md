# Phase R3 Evidence: Mainline Kairos Upgrade & Deterministic Replay Conformance — 2026-10-21

**Disposition: ACCEPTED** at the native engine and harness boundaries.

This evidence artifact certifies the successful reconciliation of repository tracking states and the upgrade of the `libs/kairos` submodule to the Wave 10 mainline release line (`f0d30e2` / v0.4.0-alpha.1) on development branch `codex/careops-mainline-upgrade-20261021` (commit `248d7a4`), verifying SimPy-parity DES resource availability, deterministic replay preservation, and 100% test pass rates across all Rust and Python test suites.

## 1. Registry & Harness Reconciliation Summary

1. **Conductor Registry Alignment (Phase R0)**:
   - Reconciled `conductor/tracks.md` and `conductor/index.md` status tables to record 100% completion (`[x]`) for all initial delivery tracks (`development_readiness_20260925`, `des_queue_preemption_20260925`, `ed_parameter_evidence_20260927`, and `generic_ed_delivery_20260925`).
   - Archived tracks moved to `conductor/archive/<track_id>` with relative symlink references preserving all cross-track dependency graphs and milestone locators.
   - Context validation: `python3 tools/context.py check` verified 0 errors across 8 tracks, 53 milestones, and 1,407 local Markdown links.
   - Task DAG validation: `python3 tools/tasks.py check` verified 223 task records with full coverage, prerequisites, and DAG validity.
   - MVP recipe validation: `python3 tools/mvp.py check` confirmed 82 MVP parents and 258 bounded leaves with exact context/objective hashes.

2. **Harness Environment & Fallback Verification (Phase R1)**:
   - Verified that `.artifacts/ci/harness-venv` provides required validation dependencies (`jsonschema`).
   - Implemented transparent fallback resolver in `tools/_harness_env.py` and connected it across `tools/validate_*.py` and `tests/test_*.py`.
   - Executed full Python test suite: 670 tests executed and passed (0 failures, 0 errors) under default system Python runner (`python3`).

## 2. Kairos Submodule Pin Upgrade (Phase R2)

1. **Submodule Mainline Advance**:
   - Advanced `libs/kairos` from legacy pin `44261eb` to mainline Wave 10 (`f0d30e2` / v0.4.0-alpha.1) incorporating:
     - Wave 9 (Tracks 62–66: native Arrow FFI spine, polyglot bridges, SoA/DES/ABM kernels, MARL VecEnv/CFR+).
     - Wave 10 (Apple Metal backend and multi-core parallelism).
   - Preserved non-dispatching scheduler event preview (`Scheduler::peek_next()`) and its specification suite (`scheduler_preview_v1.rs`) on development branch `codex/careops-mainline-upgrade-20261021` (`248d7a4`).

2. **DES SimPy-Parity Primitives Availability**:
   - Verified `kairo-ecs-des` crate availability and test suite (`cargo test -p kairo-ecs-des`):
     - `PriorityResource` (priority-ordered queueing with FIFO tie-breaking).
     - `PreemptiveResource` (work-conserving preemption with resume).
     - `ConditionWait` and `Store<T>` / `Container` primitives for complex clinical coordination.

## 3. Conformance & Deterministic Replay Gate (Phase R3)

1. **Workspace Compilation & Native Tests**:
   - `cargo check --workspace --tests`: Passed cleanly with zero compilation errors and zero warnings.
   - `cargo test --workspace`:
     - `careops-ed` library: 39 passed, 0 failed.
     - `kairo-ecs-core`: 17 passed, 0 failed.
     - `kairo-ecs-rng`: 5 passed, 0 failed.
     - `kairo-ecs-types`: 8 passed, 0 failed.
     - Integration fixtures (`conformance_fixtures`, `integration`, `scheduler_preview_v1`, `scheduler_properties`): 22 passed, 0 failed.

2. **ED Replay, Conformance & Holdout Fixtures**:
   - Ran complete suite of 29 integration test binaries in `crates/careops-ed/tests`:
     - `c61_ed_fixture_verification`: 8 passed.
     - `c62_macro_micro_holdout_comparison`: 3 passed (orthogonal exogenous vs. generative arrivals; stochastic and structural uncertainty decomposition).
     - `c63_compatibility_replay_performance`: 4 passed (deterministic replay across multi-threaded workers, Arrow manifest compatibility, scaling performance).
     - `c64_handoff_contracts`: 4 passed (snapshot stream backpressure, Wasm tick bounds, render-rate invariance, distributed/PDES bundle compatibility).
     - `e12`, `e13`, `e21`, `e22`, `e23`, `e31`, `e32`, `e33`, `e41`, `e42`, `e51`, `e61`, `e62`, `e63`, `e71`, `e72`, `e73`, `e81`, `e82`, `e83`: All passed without deviation.

3. **Deterministic Output Parity**:
   - Verified that seed-conditioned trajectories produce byte-identical episode timings and resource occupancy across repeated runs.
   - Confirmed that Macro and Micro simulation fidelity modes produce consistent holdout loss metrics.
