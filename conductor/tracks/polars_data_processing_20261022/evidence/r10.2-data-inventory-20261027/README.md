# R10.2 current data paths and baseline

Inventory captured from source commit `cfd96a72a34d7ecc101c7afc4f22b921ce90c713` on 2026-10-27. This is a synthetic development baseline and source inventory, not a release SLA, clinical validation, or proof of production suitability.

## Existing data paths

| Domain/path | Current behavior | Evidence/source |
|---|---|---|
| ED scenario input and run | CLI accepts a scenario JSON file; batch execution materializes replication results and a `BatchRunDocument`. | `crates/careops-ed/src/batch_runner.rs` (`ReplicationResult`, `BatchRunDocument`, `run_batch_with_workers`); `crates/careops-ed/src/api_runner.rs` CLI parsing and run dispatch. |
| ED batch aggregation | Mean wait is an unweighted mean over replication means; standard error uses sample variance (`n-1`) and is zero for fewer than two replications. Completion rate is total completed / total arrivals, or zero when there are no arrivals. | `crates/careops-ed/src/batch_runner.rs:175-204`. |
| ED tabular/export lane | Code builds patient, metrics and spatial schema descriptions, Parquet DDL, and an export bundle serialized as JSON. `--format arrow` and `--format parquet` select schema metadata; `--export-arrow` writes the JSON bundle. These paths do not currently write Arrow IPC or Parquet columnar files. | `crates/careops-ed/src/arrow_export.rs:174-530,532-660,661-1015`; `crates/careops-ed/src/api_runner.rs:861-886,1352-1359,1763-1792`. |
| ED metric denominators | Mean wait declares `started_patients`; completion rate uses `total_arrivals`; throughput uses horizon ticks; unfinished/censored counts are attached to records. Batch aggregate completion is pooled by arrivals, while export uncertainty is calculated over per-replication values. | `crates/careops-ed/src/arrow_export.rs:855-999`; `crates/careops-ed/src/batch_runner.rs:175-204`. |
| ED provenance/digest | ED provenance computes a SHA-256 hex digest through a handwritten helper in the `careops-ed` library. Separately, `careops-core` uses workspace `sha2` for stable identity hashing; `careops-ed-cli/Cargo.toml` declares `sha2.workspace = true`, but the CLI source has no direct use. | `crates/careops-ed/src/api_runner.rs:134-141,477`; `crates/careops-ed/src/arrow_export.rs:661-690`; `crates/careops-core/src/identity.rs`; `crates/careops-ed-cli/Cargo.toml`; `Cargo.toml`. |
| Birthing runtime | The crate exposes runtime/domain state and conformance surfaces, but has no ED-style batch/export CLI or current table/columnar export path. Its runtime tests and Python fixture consumers are separate from ED data processing. | `crates/careops-birthing/src/lib.rs`; `crates/careops-birthing/tests/runtime_conformance.rs`; `tests/` birthing fixture consumers. |

No generalized tabular ingestion/join framework or ED/birthing cross-domain table join is in the current runtime path. Existing ED fixture/consumer surfaces include `crates/careops-ed/tests/e31_public_api_tests.rs`, `e32_batch_and_checkpoint_tests.rs`, `e33_arrow_parquet_spatial_tests.rs`, `e42_heldout_macro_micro_benchmarks.rs`, `e43_downstream_consumer.rs`, and Python mirrors under `tests/ed/`; birthing fixture consumers include `tests/test_birthing_progression_cases.py` and `tests/test_birthing_profile_contract.py`. These are consumers/contracts, not evidence of production datasets. The benchmark's archived run outputs include synthetic patient-level arrival/start/completion records and their output hashes; the current CLI does not expose an event-level trace capture mode. The benchmark uses one synthetic ED scenario template with patient cardinalities 100, 1,000 and 10,000; it does not establish production join cardinality or real-data quality. Future Polars work must specify source-to-row transformations, join keys/cardinality, null handling, and denominator semantics before replacing these paths.

### Source hashes

SHA-256 values below bind the reviewed source inventory to the source commit. They were captured with `shasum -a 256` on 2026-10-27.

| Path | SHA-256 |
|---|---|
| `Cargo.toml` | `6cd0fb6ef6cd21028b203a73579b06ffb7a4309764d299bf03fab6c2f77e4e4b` |
| `Cargo.lock` | `b21dc623039d7cc0f1598aec88f1dc1dbbbc11b74fda284f26bd07bb14310315` |
| `crates/careops-core/Cargo.toml` | `cb5603c9a47a04308df8b63aecd63176fe81549e73026a6d363071010e849678` |
| `crates/careops-core/src/identity.rs` | `588fcea5fc750c07ef14b2e6e921fc8a1d28b3e3ae658d59a2c2a7991a3213cd` |
| `crates/careops-ed/Cargo.toml` | `aeca63ade72d5cf2cf3013aaaef80ed055e1866f125f9a363627980a045a403c` |
| `crates/careops-ed-cli/Cargo.toml` | `8ace75e911bf30f695f40e403f0296aa2d3ae6e6e2aca7e862bb1938c17c33e0` |
| `crates/careops-ed/src/api_runner.rs` | `20df3c447f9bc926b68e3b420b8508f324482f2286c7ede197b47216bb0560aa` |
| `crates/careops-ed/src/batch_runner.rs` | `fee753a72054d56d8cae058fe334b287e8d20ec329ad56f551ab38d5aa759255` |
| `crates/careops-ed/src/arrow_export.rs` | `b3a4615ae0e9a07d315e3b1027289e62cded68946bf0fed8b3106eed9b10edb9` |
| `crates/careops-ed/src/composite_fixture.rs` | `a02303ca5b02123a0817ee97827715d20041fb3a0011b299db79198fd9e640e7` |
| `crates/careops-birthing/Cargo.toml` | `5c63b2ee082cf928118ae777901c040351e9808722d1d42beb88e431889a25b7` |
| `crates/careops-birthing/src/lib.rs` | `0ed92a9ab3e7b90326f5ab56d1736249ccdd2a0c4d29babfdb3c59cb7545a6cf` |
| `tools/ed_benchmarks.py` | `e59a0179153eed888e77b1e6c4b2ab4dd7f002449f18dc56092410d080838171` |
| `tools/ed_benchmark_process.py` | `65b6f94a1d15e65876fc8348265ad597f39814de17f9bc32349c36c8b435f90a` |
| `crates/careops-ed/tests/e31_public_api_tests.rs` | `1fe46ed654ba53c4e9801a1f9bb32909409c07938203b4ab56ae8bece40f15f3` |
| `crates/careops-ed/tests/e32_batch_and_checkpoint_tests.rs` | `1d6e20847a72370894bd5730f21f28dad33901d8621cdd6e1420cd4ef8df95c8` |
| `crates/careops-ed/tests/e33_arrow_parquet_spatial_tests.rs` | `eea0600b85860d40028fbdd31112a077125e323f749d8a1559250e13d2c9cb2d` |
| `crates/careops-ed/tests/e43_downstream_consumer.rs` | `9923fdb46307aacd1e5f695110def0ca6dd51ed310e9ece3eaeecbd04f0fcf81` |
| `crates/careops-birthing/tests/runtime_conformance.rs` | `219293e140c1a809fc0c97fc6a24a57be079fc6466c5bc8a835bda821653ea5d` |
| `tests/test_birthing_progression_cases.py` | `aed34634567a4b91be32096b458cd625680ef3382e7040b55d0851b4d8bc70fe` |
| `tests/test_birthing_profile_contract.py` | `49ecce234f54684d8f52a79e930bc299b125e2352d1b358a95b7e5226a207dc2` |

## Dependency disposition

| Package/target | Current exact use | Disposition for R10.2 / Polars work |
|---|---|---|
| `sha2` | Workspace dependency pinned `=0.11.1`, required by `crates/careops-core/src/identity.rs`. Candidate duplicate is `crates/careops-ed/src/api_runner.rs:134-141`, called for run input digests and export provenance; `crates/careops-ed-cli/Cargo.toml` declares it but CLI source has no direct use. | Retain for core. Parent coordinator owns any bounded parent edit; ED contract semantics remain with the domain code. Only the named ED helper/unused CLI declaration could be considered in R51.2, after R50.1/R50.2 accepted receipt/value evidence and R51.1 independent contract vectors. Oracle: fixed FIPS 180-4 empty/`abc` digests plus existing input-manifest and replay hash compatibility cases. Exact prerequisite and oracle must be included in the R51.2 packet; no broad Polars blocker. |
| `tempfile` | No direct parent Cargo manifest or lock dependency. Current temporary test fixtures use standard-library helpers; no retained production staging target was identified in the Polars paths. | No adoption target in the Polars lane. Record as no-target/independent; R53-R55 remain separate optional qualification. No receipt or gate on R10/R11/R12; reconsider only if a retained migration path establishes a concrete consumer. |
| `proptest` | No direct active parent manifest reference and no package in the parent locked normal/dev dependency graph (`cargo tree --locked -i proptest -e normal,dev` reports no parent package). The root lock has a package entry from nested Kairos declarations, outside parent ownership. | No active parent target to adopt. Record as no-target/independent; R59-R61 remain separate optional qualification. Do not edit Kairos or gate Polars work. Reconsider only with a parent-owned invariant consumer and an accepted upstream receipt/value gate. |

## Synthetic development baseline

- Build: `cargo build --locked --release -p careops-ed-cli` (exit 0), at the source commit above; binary SHA-256 `ba23397eeb0090b0bd613ccf37e4acf73cf2fd94fef838d094be32b624d4706e`.
- Harness: `.venv/bin/python tools/ed_benchmarks.py --binary target/release/careops-ed --output conductor/tracks/polars_data_processing_20261022/evidence/r10.2-data-inventory-20261027/benchmark.json` (exit 0, 26 measurements).
- Host/runtime: macOS 27.0.0 arm64; Python 3.15.1; rustc/cargo 1.99.1; Kairos pin `44261eb5cf8275f132f63a3396903d116d701dbe`.
- Input template SHA-256 `ecc460f58de1958a0a3c2ce8cdb69f24fb95a22a6c4c6c4d793c0975afeb1f53`; harness SHA-256 `e59a0179153eed888e77b1e6c4b2ab4dd7f002449f18dc56092410d080838171`; process harness SHA-256 `65b6f94a1d15e65876fc8348265ad597f39814de17f9bc32349c36c8b435f90a`.
- Budget: two representative runs at 100, 1,000 and 10,000 patients; 20 additional 1,000-patient soak runs; seed 7; 10 seconds and 256 MiB peak RSS per child, with 8 MiB input/stdout caps.
- Representative worst run by size: 100 patients 0.0377 s / 2,768,896 bytes RSS; 1,000 patients 0.0415 s / 4,390,912 bytes; 10,000 patients 0.0742 s / 22,593,536 bytes. Across all measurements, maximum elapsed was 0.0750 s and maximum RSS 22,593,536 bytes. All representative runs completed without timeout, kill or stdout overflow.
- Zero-work rejection, oversized-input preflight, slow stdout consumer and blocked-child termination checks passed. `dev_full` storage stress is unverified.
- The saved report in `benchmark.json` lists the per-measurement input, output and repeat-summary hashes. The original benchmark archive is retained locally with SHA-256 `2417eb29bd2aa75eed3972ed814fc6d3f19ce5042956effbc7b31c1b512a214a`. Its 57 JSON members were verified against the synthetic generator and benchmark oracle.

The baseline is an observed starting point for later comparison only. It does not prove Arrow/Parquet file support, production-scale behavior, clinical correctness, or a release bound.
