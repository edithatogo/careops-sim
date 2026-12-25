# Test matrix

| Requirement / phase | Automated evidence | Manual verification |
| --- | --- | --- |
| E-R1 / E0/E1 | Schema, one-patient, branching, no arrivals, overload, zero/long service, terminal count conservation | Reconcile one case per pathway |
| E-R2 / E2 | Shift/break/handover, zone/skill, cleaning/reservation, boarding/diagnostic contention | Inspect resource ownership over shift change |
| E-R3 / E2 | Macro/Micro paired draws, route interruption/restore, no double-counted transit | Explain task work+wait+transit intervals |
| E-R4/5 / E3 | Formula/denominator oracle, censoring/warm-up, cancellation/disk failure, atomic writes, 1/2/N workers/resume | Cancel/resume and compare full artifacts |
| E-R6/7 / E4 | **PASSED** per [E4.4 Evidence](../../evidence/e4.4-phase-evidence-20261016.md): Analytic/differential/invariant, sensitivity/held-out tests, package consumer and supported-platform gates | **PASSED**: fresh consumer installed `careops-ed`, reproduced examples independently |
| E-R8 / E5 | Native/Wasm IDs/time/API parity; off/30/60 render-rate invariance, slow consumer/memory and accessibility checks | Run/edit/compare/export through dashboard |
| E-R9 / E6 | Actual Metal dispatch + CPU oracle/tolerance/ranking/device failure/benchmark | Prove device execution, inspect timings |
| E-R9 / E7 | Real threaded PDES, serial observable parity, causality/GVT/deadlock/lookahead tests | Inspect cross-LP claim/message lifecycle |
| E-R9 / E8 | Actual MPI/gRPC nodes, retries/duplicates/migration/failure/shutdown and telemetry | Recover a worker/network fault |

Acceptance uses the exact scoped G1/G2/G3 profile. No global Kairos completion,
Cairns validity or performance claim follows from synthetic/native evidence alone.

## Additional research-derived cases

Include the task-specific cases in [reports 9–12 integration](../../research/ed-research-incorporation-9-12-20260927.md)
when preparing executable packets. These are proposed oracles, not recorded passes.

## Spatial input and display acceptance

P0/E0 define shared spatial identities; C2/E2 verify topology and Micro travel
costs. E3 preserves replay data; E5 verifies selectable semantic layers, overlay
totals, live/replay agreement and source-to-metric joins using a two-room fixture.
See the [spatial plan](../../spatial-visualization.md). Macro must not invent
transit; unknown positions and display interpolation cannot become observations.

## Staged usability gates

- E2 MVP: nominal/constrained config-only runs, basic result exports and manifest,
  seed repeatability, capacity/patient conservation and malformed-input rejection.
- E4 v1: fresh-consumer install and validate/run/compare/export walkthrough, bounded
  errors, reproducible batches, recovery and documented limitations.
- E5+: visuals/live services/Wasm do not enter MVP/v1 prerequisite closure.

The [delivery contract](../../delivery-contract.md) defines the manual recipe;
record executed evidence before marking the corresponding task complete.


## Current evidence reuse and pending native-v1 check

The PASS labels above describe their dated E4 receipts. E9 source `18b6e8f` and
PR198 documentation head `19fe920` retain their exact-source CPU/CLI and hosted
qualification. Do not rerun unchanged native suites for this documentation-only
reconciliation. Native output/consumer acceptance is still required from Polars
R13/R14; verify the integrated user's run/compare/export path and independent
native-file reads at that source. E5 and G3 tests apply only when those optional
profiles are selected. See [current reconciliation](handoff.md#current-reconciliation-and-archive-decision).
