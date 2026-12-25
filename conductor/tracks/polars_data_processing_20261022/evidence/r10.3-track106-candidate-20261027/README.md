# R10.3 compatibility attempt 2 — reviewed Track106 descendant

Date: 2026-10-27. Parent base: `3a257e782dd9b4be9bf2c860dbd71fac119c27e7`. Candidate Kairos commit: `b9b8448dc03c96835bfd7405385a7baff4a811d6`, the reviewer-assessed Track106 API restoration based on `5692e6a9`. Baseline CareOps pin: `44261eb5cf8275f132f63a3396903d116d701dbe`.

## Candidate checks

Rust/Cargo 1.99.1 `cargo check --workspace` passed. The two R10.3 reference tests passed, and the focused `e33_arrow_parquet_spatial_tests` suite passed all 9 tests. `cargo fmt --all -- --check` passed.

The required `cargo test --locked --workspace` did not pass: the existing `careops-core` test `allocation_kairos_conformance.rs` cannot import `FlowRuntime`, `RequestId`, `RequestState`, or `ResourceId` from the candidate's `kairo-ecs-des`. These types/runtime are absent from the 5692-based candidate; this is broader than the bounded Track106 `Scheduler::peek_next` compatibility patch. The existing integration test exercises CareOps staged allocation against the Kairos FlowRuntime, so removing or skipping it would weaken the requested consumer gate. Full compiler output is in `workspace-tests.log`.

Because the workspace consumer gate failed, the release CLI build and synthetic benchmark were not run. Candidate `Cargo.lock` resolution was diagnostic only; its delta is preserved as `candidate-lock-b9.patch`. The parent pin and lock were restored unchanged to the accepted baseline. This attempt does not accept the candidate or advance R10.3.

## Trace-once test disposition

Reviewer-agent analysis confirmed that the current reference test verifies patient-row values but does not count simulation invocations. The narrow count seam belongs with R11.1, which already plans run-invocation-count tests; R11.2 owns capturing traces during original replications and removing export-time reruns. Keep the current reference assertions as R10.3 baseline checks and require the explicit count test with the R11 implementation.

## Next blocker

R10.3 remains blocked until the parent has a reviewed compatibility path for the removed Kairos DES FlowRuntime API, or a separately reviewed consumer migration preserves this integration contract. No pin or lock update is accepted here.
