# R10.2 — Tabular consumer inventory and baseline

**Disposition:** accepted for source inventory and bounded synthetic baseline. No runtime/domain source, lockfile, or Kairos pin changed. This is development evidence, not a clinical, operational, release, or product-performance claim.

## Source and environment

- CareOps source: `eb8a9e6a36ad32dad2943c89f506daaf70581608` (`codex/careops-a52-review-fixes-20261025`).
- Parent Kairos pin: `44261eb5cf8275f132f63a3396903d116d701dbe`.
- Host: macOS 27.0.0, arm64; Python 3.15.1; Rust/Cargo 1.99.1.
- Release binary: `.artifacts/r10.2-baseline/target/release/careops-ed`; 1,373,968 bytes; SHA-256 `52da9244b369dd933d42669d5adb08a3e6867ddf9150a4fdeec030976655c194`.
- Input template `crates/careops-ed/examples/one_patient.json`: SHA-256 `ecc460f58de1958a0a3c2ce8cdb69f24fb95a22a6c4c6c4d793c0975afeb1f53`.

## Current paths, formats and consumers

| Owner/path | Current data shape and format | Cardinality / consumer notes |
|---|---|---|
| `crates/careops-ed/src/api_runner.rs` | Single-run `RunDocument` manifest plus patient summary in JSON; summary CSV; Arrow-schema and Parquet-schema description JSON; batch run JSON | CLI `careops-ed` and E3.1/E3.3 Python and Rust consumers read these contracts. |
| `crates/careops-ed/src/batch_runner.rs` | Replication records, aggregate metrics, checkpoints and partial markers serialized as JSON | One replication result per replication index. Generic experiment checkpointing is a durability/control contract and must not be replaced by tabular telemetry semantics. |
| `crates/careops-ed/src/arrow_export.rs` | `ArrowExportBundle` has patient, metric and spatial row vectors plus schema metadata, provenance and Parquet DDL; `--export-arrow` serializes the bundle to JSON | Patient rows are one per patient per replication. Spatial rows are one for the arrival-to-treatment leg, plus one exit leg when completed. Patient ID -> resource lookup and resource ID -> location lookup are intended 1:1 after scenario validation; this exporter currently uses first-match/fallback lookup for a missing workload and a default location for a missing resource mapping. Keep those assumptions explicit in replacement oracles. The object names do not mean a physical Arrow/Parquet file is written. |
| `crates/careops-ed/src/composite_fixture.rs` | In-memory patient lifecycle lists, `RunSummary`, capacity comparison and calibration trace records; manual CSV summary/trace writers | ED fixture consumers include E2/E3 tests and synthetic calibration helpers. Queue/in-flight/completed conservation and unique bay allocation are existing domain rules, not generic join behavior. |
| `crates/careops-ed/src/disposition.rs` | Patient pathways joined to synthetic disposition bindings by patient ID | Exact one binding per configured patient; duplicate, missing and unknown IDs reject. A decision row appears only when the treatment episode completes. |
| `crates/careops-birthing/src/lib.rs` | In-memory bounded episode, event-window and trajectory structs; no serialized tabular export path in this crate | The B1 synthetic fixture `tests/fixtures/birthing_progression_cases.json` has 8 cases (SHA-256 `94c091377faff81612ddf0b27ee3f1daaab8479db2675c9be707e794a048c151`). It is behavioral event evidence, not a dataset or performance sample. |
| `crates/careops-core/src/experiment/runner.rs`, `crates/careops-core/src/identity.rs` | Generic replication/checkpoint/run documents and versioned identity snapshots in JSON | Shared durability and identity contracts. Keep manifests, checkpoints and snapshots as control/provenance documents; tabular processing must not take ownership of their semantics. |
| `tools/ed_benchmarks.py` / `tools/ed_benchmark_process.py` | Deterministic synthetic JSON input, JSON patient rows, trace hashes, wall time and child peak RSS | Existing ED CLI harness; independent FIFO oracle checks every expected patient row. This is the only current bounded wall/RSS baseline found for the inventory. |
| `tools/validate_ed_capacity.py`, `tools/validate_ed_parameters.py`, `tools/validate_ed_profile_pack.py`, `tools/p02_merge_panel.py` | JSON profile/parameter validation and owner-review CSV | Configuration/governance authoring and validation, not runtime table transformations; retain as distinct consumers unless a later source-backed task proves otherwise. |

Current ED scenario validation rejects duplicate patient IDs, resource IDs and unresolved patient/resource/location references. That supports the intended one-to-one lookups, but the export function itself retains fallback behavior. `pathway.rs` and `disposition.rs` also validate their identity/binding sets; migration tests should preserve rejection behavior and cardinality before joining.

No physical Parquet or Arrow IPC writer/reader is present in the CareOps ED source inspected for this task. The existing `generate_parquet_schema_ddl` returns DDL text; current tests assert schema/bundle JSON and CSV. The relevant existing consumers are `crates/careops-ed/tests/e31_public_api_tests.rs`, `e32_batch_and_checkpoint_tests.rs`, `e33_arrow_parquet_spatial_tests.rs`, `e43_downstream_consumer.rs`, `c63_compatibility_replay_performance.rs`, `tests/ed/test_e31_cli_api_suite.py`, `tests/ed/test_e33_arrow_spatial_cli.py`, and the D3.4 benchmark harness. Keep historical scenario and output fixtures; regenerate only migration-owned fixtures after a behavioral baseline is accepted.

## Statistical definitions and migration hazards

- `compute_batch_aggregates` averages per-replication mean wait values without weighting by replication patient counts; its standard error uses sample variance across replications. Completion rate is pooled completed / pooled arrivals.
- `arrow_export.rs` reports mean wait with `started_patients`, completion and censor rates with `total_arrivals`, throughput using `horizon_ticks`, and mean elapsed using `completed_patients`. Values and denominators must be independently characterized; do not silently reinterpret the existing mixed aggregation levels.
- `api_runner.rs` scenario comparison uses total arrivals for counts, completed patients with observed wait intervals for mean wait, completed patients with elapsed intervals for mean elapsed, and peak concurrent bay occupancy for peak occupancy.
- `generate_arrow_export_bundle` reruns the scenario once per replication to recover detailed patient traces after the batch has run. It hashes `scenario_id` bytes as `input_sha256`, rather than the effective scenario input. These are direct R11/R13 migration targets; preserve the old output as a baseline, then test capture-once and effective-input hashes separately.
- `run_summary_to_csv` and related writers are hand-built strings. Preserve the current columns and missing-value semantics while adding explicit escaping, limb fields, and independent-reader checks in the owning migration tasks.

## Bounded ED trace and resource baseline

The existing harness generated FIFO cohorts with seed 7, arrival tick 1, work 2 ticks and horizon `2*n + 2`. It ran two representative cases at each size (100, 1,000, 10,000), plus 20 repeated 1,000-patient soak runs. Every representative and soak group had one stable canonical summary hash; raw JSON hashes vary because timestamped input filenames are embedded in outputs.

| Patients | Input / output bytes | Logical trace SHA-256 | Child elapsed min / median / max | Peak RSS min–max |
|---:|---:|---|---:|---:|
| 100 | 21,123 / 27,113 | `85eb2649d09f91708c2f43d8101c66bf3b77f69baf7a4d0869eba40ffe27b646` | 0.020130 / 0.040276 / 0.060423 s | 2,981,888–2,998,272 bytes |
| 1,000 | 193,025 / 266,722 | `af64482c4549d3d10e83eead15068735a562d9ac529210067537edbfee90b054` | 0.083147 / 0.092818 / 0.102489 s | 5,324,800 bytes |
| 10,000 | 1,912,027 / 2,698,731 | `24937448bf0b387820975dac9e03e1aa769540adde92324dd78456ac4bc9edc0` | 0.147646 / 0.153657 / 0.159667 s | 32,145,408–34,291,712 bytes |

The 20-run 1,000-patient soak kept the same trace hash; elapsed was 0.037550–0.127883 s (median 0.059074 s), RSS 5,275,648–5,636,096 bytes. Slow-consumer output passed at 0.313645 s / 32,423,936 bytes; blocked-output termination passed at 0.288842 s / 32,243,712 bytes. Zero-work rejection and oversized-input preflight passed. `/dev/full` was **unverified** on this macOS host. Harness budgets are 10 seconds and 256 MiB per child; this synthetic FIFO workload is not a representative ED workload or a Polars comparison.

## Reproduction and retained artifacts

From `${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`, at source `eb8a9e6a36ad32dad2943c89f506daaf70581608`:

1. `env CARGO_TARGET_DIR=.artifacts/r10.2-baseline/target rustup run 1.99.1 cargo build --locked --release -p careops-ed-cli` — exit 0; release build reported 52.31 s.
2. `./.artifacts/b0.3-profile-contract/venv/bin/python tools/ed_benchmarks.py --binary .artifacts/r10.2-baseline/target/release/careops-ed --output .artifacts/r10.2-baseline/ed-baseline.json` — exit 0; 26 measurements and all harness assertions completed.

Ignored local raw artifacts are retained under `.artifacts/r10.2-baseline/`; the benchmark report contains per-run input/output/logical-trace hashes. `ed-baseline.json` SHA-256 is `1e06c47bba2758c74380972849a190db8ddfd35ec95ed8da0b6bf018147a575f`. The 60-file raw/log manifest `artifact-manifest.json` SHA-256 is `9c750710891fa0e8eece7068464b4ed151599f230f60a06a4f9d9892c54efafb` (23,295,220 bytes). Build log SHA-256: `6a46ce192f6b09a54db1a5b2e35eed0c6f9992d33a3c8f53c4987cef504250df`; benchmark log SHA-256: `0bbeaa175e6143f94f61b49aa80842cc23bc4af151ed9337a96284809d2fb176`.

## Limits and next gate

This baseline characterizes existing synthetic code only. The eight-case birthing fixture is retained as accepted bounded event evidence; there is no current birthing table export or equivalent benchmark, so birthing performance remains unmeasured. No new joins, outputs or clinical metrics are implied.

R10.2 is complete. R10.3 is the next DAG task, but the direct downstream consumer-owner review remains pending in `conductor/dependency-handoffs.json`. Before changing the parent pin or lockfiles, reconcile the later Kairos Track 70 source changes and bind the consumer/API compatibility packet to the exact accepted source and consumer owners. Parent pin remains `44261eb5cf8275f132f63a3396903d116d701dbe`.
