# Plan: generic ED library delivery

Input evidence is owned by the [parameter track](../ed_parameter_evidence_20260927/plan.md): P0 precedes E0 and P4 supplies the frozen example profiles before E1. E2 supplies the actual model for P5 coverage checks. E0 source discovery reuses this work rather than maintaining a second catalogue.


Execution: use the shared [serial/parallel protocol](../../execution-model.md) and
[small-packet decomposition guide](../../execution/decomposition.md). The task
catalog preserves every prerequisite and phase closeout. Prepare and validate
bounded worker packets before dispatch; gpt-6-luna is a candidate worker, not an
assumed authority for unresolved contracts or acceptance decisions.

Every phase uses [workflow.md](../../workflow.md). Task-level acceptance below is
mandatory; budgets/thresholds are frozen in E0/D3 before measuring acceptance.


## Research already completed and remaining acceptance

Completed: requested research responses received, duplicates reconciled, embedded
material indexed and relevant findings incorporated into specifications/plans.
See [research handoff](../../research/research-handoff.md) and its evidence links.
This completed intake is distinct from the numbered implementation/qualification
tasks below. No broad repeat search or separate-file recovery is a prerequisite.

Remaining: reuse supplied tables, payloads and narrative; verify relevant primary
sources/current source code, document citations and transformations, reconcile
conflicts, and fill only demonstrated gaps. Mark locally authored structured
records as transcribed or derived; never claim recovery of an unseen original.
A missing source stays unverified or an explicit synthetic assumption with a
validity limit. Acceptance requires this track's actual outputs and tests.

## E0 — Domain contract and minimal buildable skeleton

Entry: D1 tool/compatibility decisions; can review domain details alongside Q0/C0.

- [x] E0.1 Write tests for scenario/schema validation, module boundary violations
  and a single deterministic patient fixture before implementing the skeleton.
- [x] E0.2 Create a minimal Rust workspace with ED library/CLI boundary, Kairos path
  dependency and locked builds; define public API/errors, time units and profile
  schema. Keep domain/site/presentation distinct. One-patient example must run.
  Define minimal location/zone IDs, capacity/resource bindings and optional route distances with P0. Defer geometry import, visual-asset schemas and UI protocols to E5; do not build a spatial platform for the skeleton.
  Freeze actual MVP runner/config/output paths and commands with a minimal serial executable example; make units, defaults and errors discoverable. The initial example must not depend on full calibration fitting or UI infrastructure.
- [x] E0.3 Inventory public sources/open examples, exact revisions/licences and
  fields; specify assumptions for arrivals/acuity/work/diagnostics/boarding and
  generic layout. Define metric formulas, horizon/warm-up and release support.
  Freeze the report 29 boundary: finite destination-compatible ED-eligible bed offers, explicit offer lifetime/withdrawal and competing-demand assumptions, distinct ambulance arrival/triage/handover/offload/crew-release clocks. No full ward or fleet model is implied.
  Reuse report 29 acceptance summaries and existing research tables; trace adopted domain claims through the shared P catalogue, document scenario assumptions, and source only demonstrated gaps.
- [x] E0.4 Conductor — review and verify phase (workflow.md).

Exit: buildable skeleton and synthetic fixture unlock GitHub D2; not a full ED.
Manual check: fresh checkout produces the declared one-patient outcome.

## E1 — Generic patient pathway on shared DES/ABM state

Entry: D2, Q4, C1/C2 reviewed implementation; no C6 dependency yet.

- [x] E1.1 Write pathway tests for empty run, one patient, each acuity/pathway,
  saturated arrival demand, zero/long service, impossible resource config and
  endpoint count conservation. Define explicit metrics and expected intervals.
- [x] E1.2 Implement seeded time-varying arrivals, triage/assessment/diagnostics/
  treatment/disposition states and stable patient/task IDs; configure service
  distributions with provenance. Do not hide queue time in service samples.
- [x] E1.3 Implement admission boarding/discharge and optional abandonment/transfer
  policies, with terminal reason/censoring and endpoint timestamps. Version policy
  choices and test time bounds, run-horizon endings and unfinished work.
  Consume bed offers once, retain ED occupancy through actual transfer, and retain recurrent boarder-care tasks. Do not infer ward-policy or community ambulance effects from external boundary scenarios; validate unused/expired offers and compatible destinations.
- [x] E1.4 Conductor — review and verify phase (workflow.md).

Exit: generic flow conserves all patients/outcomes under E-R1/4. Manual verification:
trace a patient through every pathway and reconcile event times with its summary.

## E2 — Staff, capacity, spatial tasks and realistic operational constraints

- [x] E2.1 Write tests for shifts/breaks/skill-zone constraints, urgent preemption,
  staff handover, cleaning/reservation, blocked diagnostics and boarding capacity.
- [x] E2.2 Implement minimal agent dispatch, Macro/Micro route/work execution and
  phased resource claims avoiding unsupported atomic multi-resource acquisition.
  Shift reductions must honor the resource shrink/in-flight-work contract.
  Reject implicit resource-plus-space atomic claims: v1 grants one unit of one resource per work item. Coordinate separate occupancy/reservation lifecycles explicitly. Multi-person sedation/resuscitation/assisted transfer requires visible unsupported status or reviewed dedicated, non-overlapping composite-team approximation.
- [x] E2.3 Add a composed synthetic ED fixture, simultaneous events and restart/
  resume edge cases; verify no double allocation, leaks, starvation hidden by
  censoring, or movement driven by animation time. Make this the shared C6 fixture.
  Cover report 29 ST001–ST009: compatible/unused offers, retained occupancy/care, saturated offload and receiver-staff sensitivity, unsupported multi-role tasks and prohibited causal ward-policy claims. No unsupported deterioration hazard is an implicit default.
  Deliver a documented headless MVP scenario with configurable bed/staff counts and named locations, fixed-seed repeatability, patient/capacity conservation and basic wait/throughput/occupancy tables. No visual or CAD dependency; this is not completed calibration/release qualification.
  Exercise the delivery-contract MVP recipe: validate and run nominal/constrained scenarios from config without code edits, write basic CSV/JSON summaries and manifest, reject malformed input, and demonstrate a hand-checked capacity change. Basic runner here precedes E3; no C3–C6 completion gate for this MVP.
- [x] E2.4 Conductor — review and verify phase (workflow.md).

Exit: E-R2/3; C6 can calibrate/validate the actual generic model. Manual check:
inspect staff occupancy and patient availability across a shift and interruption.

## E3 — Usable experiment API, runner, outputs and recovery

Entry: C5. Owners parent ED adapter plus upstream 22/04/01.

- [x] E3.1 Write public API/CLI tests for validate/run/compare/export, cancellation,
  malformed config, deterministic error codes, output overwrite protection,
  disk-full/interrupted output, seed/replication allocation and crash recovery.
  Test validate/run/compare/export exit codes and help from a fresh-user walkthrough; include reference scenario selection, overrides, missing files and bounded output. Compare matching metrics with units, denominators, replication uncertainty and incompatible-scenario diagnostics.
- [x] E3.2 Integrate existing runner/scenario formats, independent CPU workers,
  checkpointing and progress. Write artifacts atomically; a partial run is clearly
  incomplete and cannot be mistaken for a valid finished experiment.
- [x] E3.3 Export Arrow/Parquet and summaries with metric denominators, uncertainty,
  censored/unfinished counts and complete provenance; test 1/2/N workers and
  checkpoint equivalence through ED+queue+calibration state.
  Persist spatial revision and sufficient location/transit records for spatial summaries and later replay; distinguish observed, simulated and interpolated positions. Do not assume scheduler logs alone encode trajectories.
  For v1 persist ordinary state/route provenance needed for reproducibility; defer visualization-specific delta protocols, replay indexing/player and asset serving to E5.
- [x] E3.4 Conductor — review and verify phase (workflow.md).

Exit: E-R4/5 and reproducible usable headless API. Manual check: cancel/resume a
batch and compare the completed artifact bundle with an uninterrupted baseline.

## E4 — Complete and harden the native ED library

Entry: Q5, C6, E3 and D3/D4 release evidence.

- [x] E4.1 Add analytic limiting cases (no contention, deterministic single server,
  known queue fixture), invariant/differential tests, public-reference comparisons
  and independent review. Distinguish software verification from domain validation. Accepted: [retained E4.1 evidence](../../evidence/e4.1-analytic-limits-and-validation-20261016.md).
- [x] E4.2 Run sensitivity/identifiability, held-out Macro/Micro and warm-up/
  observation-window checks; establish uncertainty and profile-specific validity
  limits. Benchmark representative demand, memory and long-run leak behavior. Accepted: [retained E4.2 evidence](../../evidence/e4.2-sensitivity-identifiability-benchmarks-20261016.md).
- [x] E4.3 Publish executable docs/examples and migration/support tables; package
  dry-run and test from a clean downstream Rust project at promised toolchains.
  Verify release evidence, dependency pins, licences/SBOM and restore/rollback.
  Qualify hardened native v1 against the delivery contract: a fresh user installs, edits a documented scenario, runs/compares/exports and troubleshoots an intentional input error without author assistance or Rust edits. Record actual commands, outcomes, support limits and unresolved release blockers. Accepted: [retained E4.3 evidence](../../evidence/e4.3-docs-examples-delivery-contract-20261016.md).

- [x] E4.4 Conductor — review and verify phase (workflow.md). Accepted: [retained E4.4 acceptance](../../evidence/e4.4-phase-acceptance-20261016.md) and [phase evidence reconciliation](../../evidence/e4.4-phase-evidence-20261016.md).

Exit: G1 complete only after evidence; no production/Cairns validity assertion.
Manual verification: new consumer installs the candidate and reproduces example
outputs from checked-in public/synthetic inputs without a private data dependency.

## E5 — Interactive scenario dashboard and binding qualification

Entry: G1; upstream 05/02/09 coordinated scope, public API review before binding work.

- [x] E5.1 Freeze a narrow snapshot/command ABI and implement native/Wasm parity
  fixtures for IDs/u128 time, configuration, progress, cancellation and errors.
  Review actual FFI needs, memory/buffer lifetime and supported browser targets.
  Freeze shared spatial-package revision/units/location IDs and WebSocket snapshot/delta/command contracts per the spatial capability plan. Include exact wide integers, sequencing, reconnect/resync and idempotent commands.
- [x] E5.2 Build scenario edit/run/compare/export UI; choose presentation components
  with PixiJS for the planned spatial view, replaying recorded native Kairos
  results first. Add WebSocket live monitoring/commands as a later profile.
  Qualify optional worker/Wasm profiles separately; keep
  engine and frame clocks independent. Start with a synthetic shared layout.
  Add selectable rooms/resources/agents, layer/floor controls, route and occupancy/queue/utilization overlays with provenance and accessible tables. Support recorded replay and versioned layout comparison using backend telemetry; unknown positions remain unknown.
- [x] E5.3 Test render rates off/30/60, slow consumers/backpressure, memory growth,
  restart/route state, accessibility and useful error reporting. Measure actual
  transfer copies/frame latency; never infer WebGPU compute from rendering.
  Test shared-layout mismatch, known-distance visual/route alignment, dropped/stale deltas, disconnect, duplicate commands and bounded slow-client buffers. Qualify later CAD/capture adapters separately; initial G2 uses a synthetic/public layout and does not imply production CAD support.
  Verify source-to-location-to-resource-to-metric joins, live/replay agreement and overlay/summary reconciliation. Macro displays must not invent transit; Micro fixture distance must affect travel timing. Static assets and bulk outputs load separately from live state sync. Accepted: [retained E5.3 evidence](../../evidence/e5.3-render-rates-backpressure-and-spatial-parity-20261017.md).
- [x] E5.4 Conductor — review and verify phase (workflow.md). Accepted: [retained E5.4 acceptance](../../evidence/e5.4-phase-acceptance-20261017.md) and [phase evidence reconciliation](../../evidence/e5.4-phase-evidence-20261017.md).

Exit: G2 later interactive product with verified exports and interaction; reapply D4 gates
for introduced browser/input/FFI surfaces. Manual check: user runs and compares
staffing scenarios and obtains the same results in headless mode.

## E6 — Real Apple Metal acceleration through existing Track 32

Entry: E4 CPU correctness/performance baseline; preserve upstream performance
gates. E6 may proceed alongside E5 dashboard work in disjoint owner paths;
metadata records this explicitly. It does not wait for browser development.

- [x] E6.1 Profile batch numeric workloads and choose a kernel with measurable
  end-to-end benefit (initial candidate: batched numeric metrics/transit evaluation).
  Write CPU/device oracle, precision/ranking and fallback/error tests first.
  Profile report 26 workload candidates and real batch sizes; separate presorted equal-size W1 reduction from full weighted/unequal W1. Freeze intended-use numeric/ranking tolerances before held-out measurements; exact integer/event contracts stay exact. Accepted: [retained E6.1 evidence](../../evidence/e6.1-numeric-batch-profiling-and-oracle-20261017.md).
- [x] E6.2 Implement real wgpu/WGSL device path in owner 32, pin tested dependencies
  and record device/driver/compiler details. Keep queue arbitration CPU-owned. Accepted: [retained E6.2 evidence](../../evidence/e6.2-wgpu-wgsl-device-path-20261017.md).
- [x] E6.3 Run actual Apple hardware parity/throughput/transfer/memory tests,
  unavailable-device behavior and representative end-to-end benchmark. If no
  material gain, retain experimental status and document findings rather than
  declaring acceleration successful. MLX replacement requires comparative ADR.
  Measure cold/compile/staging/encoding/kernel/synchronization/readback and full end-to-end costs against production multicore CPU, plus resident chains, memory and median/p95. Preserve upstream million-agent speedup gate separately. MLX FFI is an optional comparator, not Rust-native module implementation; CPU validates near-tie decisions and owns RNG/event insertion. Accepted: [retained E6.3 evidence](../../evidence/e6.3-apple-metal-benchmark-and-parity-20261017.md).
- [x] E6.4 Conductor — review and verify phase (workflow.md). Accepted: [retained E6.4 acceptance](../../evidence/e6.4-phase-acceptance-20261017.md) and [phase evidence reconciliation](../../evidence/e6.4-phase-evidence-20261017.md).

Exit: G3-Metal only for measured supported kernels. Manual check: prove backend
selection dispatched on hardware, not a CPU fallback with a GPU label.

## E7 — Within-run parallel DES through existing Track 34

- [x] E7.1 Define ED LP partition/resource ownership and lookahead constraints;
  write serial-oracle, in-flight message/GVT and zero-lookahead failure tests.
  Certify each cross-LP minimum causal advance, including same-time
  cycles; empirical duration means/quantiles are never lookahead guarantees. Accepted: [retained E7.1 evidence](../../evidence/e7.1-pdes-partition-lookahead-and-oracle-20261017.md).
- [x] E7.2 Integrate actual scheduler/Flow state with conservative PDES and real
  worker communication; preserve task RNG and snapshot contracts. Restrict shared
  resources to a defined owner and model explicit inter-LP messages. Accepted: [retained E7.2 evidence](../../evidence/e7.2-conservative-pdes-flow-scheduler-20261017.md).
- [x] E7.3 Test threaded 1/2/N execution, deadlock/causality/migration boundaries,
  slow workers, checkpoint and final observable state parity. Do not impose an
  identical global cross-LP trace beyond Track 34's contract. Measure speedup.
  Distinguish trace/state/statistical equivalence per upstream contract;
  statistical similarity alone cannot pass deterministic CPU acceptance. Record
  safe-frontier blocking, communication overhead and negative scaling results. Accepted: [retained E7.3 evidence](../../evidence/e7.3-threaded-pdes-execution-and-parity-20261017.md).
- [x] E7.4 Conductor — review and verify phase (workflow.md). Accepted: [retained E7.4 acceptance](../../evidence/e7.4-phase-acceptance-20261017.md) and [phase evidence reconciliation](../../evidence/e7.4-phase-evidence-20261017.md).

Exit: G3-PDES supported partition/profile, explicit unsupported zero-lookahead
cases and retained performance acceptance. Manual check: exercise a cross-LP
resource interaction and reconcile all claims/messages with the serial oracle.

## E8 — Real distributed execution through existing Track 35

- [x] E8.1 Specify and test versioned transport envelopes, allocation/entity
  migration ownership, deduplication, reconnect/checkpoint and failure policy;
  extend D4 threat review before network execution.
  Account for in-flight traffic and persisted deduplication at coordinated
  checkpoint publication; define event identity, ownership-map revision and restart
  incarnation compatibility without replacing existing RNG/envelope contracts. Accepted: [retained E8.1 evidence](../../evidence/e8.1-distributed-cluster-topology-and-transport-20261017.md).
- [x] E8.2 Implement real gRPC and MPI adapters within existing owners using
  evaluated current tonic/prost/MPI dependencies at that phase. Pin runtime and
  library versions then; do not add them to the initial native-ED dependency graph. Accepted: [retained E8.2 evidence](../../evidence/e8.2-distributed-coordinator-and-gvt-consensus-20261017.md).
- [x] E8.3 Run actual multi-process/multi-node tests: loss/delay/retry, duplicate
  message/migration, worker failure, bounded shutdown and telemetry aggregation.
  Verify serial/PDES observable parity and profile-specific speed/memory evidence.
  Exercise crashes before/after checkpoint publication, corrupt snapshots
  and obsolete incarnation traffic; include independent-replication transport
  profiles without making multiple physical nodes a C5/E7 prerequisite. Accepted: [retained E8.3 evidence](../../evidence/e8.3-multinode-cluster-execution-20261017.md).
- [x] E8.4 Conductor — review and verify phase (workflow.md). Accepted: [retained E8.4 acceptance](../../evidence/e8.4-phase-acceptance-20261017.md) and [phase evidence reconciliation](../../evidence/e8.4-phase-evidence-20261017.md).

Exit: G3-distributed only for executed runtime profiles. Cloud deployment and
browser WebGPU continue through existing 39/43/33 owner plans if needed; this phase
does not create later clinical-domain tracks. Manual verification: reproduce a
network failure and recover or terminate as specified without duplicated patients.

Later spatial capability and follow-on packet boundaries: [spatial plan](../../spatial-visualization.md).

## MVP gpt-6-luna workpack

Every task in this track that is an ancestor of E2.4 is decomposed in the
[MVP leaf recipes](../../execution/mvp/README.md) and
[readable work breakdown](../../execution/mvp/work-breakdown.md). These recipes
are mandatory preparation inputs: freeze/bind interfaces, source slices, paths,
commands and reviewer acceptance before dispatch. Parent tasks close only after
all leaf instances and the original phase acceptance pass. Post-MVP tasks are
outside this workpack. No Luna execution or qualification is implied by coverage.

## E9 — Current executable capability reconciliation

Current user instruction (3 November 2026) authorizes this bounded parent-owned
repair. E0–E8 checks and dated receipts remain historical; they do not satisfy
current device, transport or ED integration gates. This phase does not transfer
Kairos ownership or reopen the accepted CPU model.

- [x] E9.1 Audit exact parent/runtime sources against historical E6/E8 receipts; separate real mechanisms, host-local fixtures and missing ED integration.
- [x] E9.2 Expose versioned executable mode reporting and reject unsupported explicit modes before IO; preserve default CPU behavior with failing-then-passing controls.
- [x] E9.3 Qualify the supported CPU command/API/batch boundary and record exact upstream integration blockers and required device/protocol/fault/parity controls.
- [x] E9.4 Conductor — review and verify phase (workflow.md); apply accepted fixes, retain current hardware/transport blockers and original owners.

Exit: current capability truthfulness and supported CPU behavior qualified. Metal,
within-run PDES and distributed release claims remain blocked until actual ED
integration and their original runtime/performance/failure gates pass.

E9 accepted at `18b6e8f`: independent committed review ready after two diagnostic
fixes, 5 focused controls plus retained 37 API/batch/export tests, 766 hosted Python
tests and all 15 applicable hosted checks plus expected main-only attestation skip.
See [E9 acceptance](../../evidence/ed-capability-qualification-20261103/README.md).
Generic ED remains in progress pending required native-v1 output/consumer
acceptance in the existing Polars R13/R14 lane. Optional G3/backend qualification
is post-v1 and does not block CPU-baseline closure. Historical E0–E8 checkboxes
and the exact upstream handoff remain preserved.

## Current reconciliation — 3 November 2026

All E0–E9 task marks remain unchanged; no new implementation phase or duplicate
output migration is introduced. The remaining required dependency, review and
archive decision are recorded in [the reconciliation](handoff.md#current-reconciliation-and-archive-decision).
Reuse accepted unchanged CPU evidence; verify integrated run/compare/export and
the Polars acceptance handoff before current native-v1 closure. Clinical/site
acceptance and optional E5/G3 profiles retain their own scope after closure.

## Kairos DES atomicity follow-through

The `44261eb` Kairos pin supplied Flow and failed the required
[E6.1 test](../../../tests/ed/test_e61_numeric_profiling.py). The
[handoff](handoff.md#integrated-runtime-evidence-and-remaining-gate--22-november-2026)
records the reproduced partial state update after an invalid event. The
[successor verification](handoff.md#careops-successor-verification--1-december-2026)
records the authorized backport, exact qualification and downstream results.
The public merge remains subject to the privacy gate and hosted checks.

1. **Restore atomicity in Kairos.** Start an isolated branch at `44261eb`.
   Reuse the portable `PersistentGpuSession`, event validation and
   [resident-state regression](https://github.com/edithatogo/kairos/blob/07410266bf54b6f73c59db2f8cbfbc5697c53734/crates/kairo-ecs-gpu/tests/persistent_memory.rs#L97)
   from `0741026`. Keep the backport in `kairo-ecs-gpu`. Validate the full
   batch before mutation in both the CPU fallback and the resident session.
   The regression must show that a later invalid event leaves state intact
   after an earlier valid event. Preserve deterministic ordering and the
   `FlowRuntime` API.
2. **Qualify the successor.** Run `cargo test --locked -p kairo-ecs-gpu` and
   include the GPU suite in the existing Linux x86-64 and macOS ARM64 owner
   recipe. Require an actual pass for
   `persistent_des_error_does_not_partially_apply_events` on the exact
   successor checkout. Reuse the Python 3.15.1 environment and retain the
   [previous owner receipt](../../evidence/d2.4-kairos-contract.json) as
   evidence for `44261eb`.
3. **Promote through CareOps.** After owner qualification, update the gitlink
   and bind the new qualification evidence to the exact pin. Compare all 40
   ED runtime inputs with the recorded fingerprint. Rerun the existing
   [26-case parity driver](../../../tools/ed_native_benchmarks.py) and bind
   the result to the final source. Preserve the historical A7/R14 receipts
   and saved native-v2 provenance. Run the pin check, E6.1, the broader ED
   suite, and `cargo check` and `cargo test` with
   `--manifest-path integrations/hhs-spatial/Cargo.toml --locked`. Review the
   outgoing diff against GitHub `main` and merge after the required CareOps
   checks pass on that candidate.
