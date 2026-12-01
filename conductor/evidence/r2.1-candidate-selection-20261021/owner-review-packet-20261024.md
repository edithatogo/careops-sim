# R2.1 Owner Review Packet — candidate `8282b1ab`

**Prepared:** 2026-10-24
**Track:** `repo_reconciliation_kairos_upgrade_20261020` (R2.1)
**Parent pin (unchanged):** `44261eb5cf8275f132f63a3396903d116d701dbe`
**Proposed candidate:** `8282b1ab45669a667bda3be2862272447544ba44`
(`codex/e61-numeric-batch-profiling-oracle-20261017`)
**Planning main (divergent, not a target):** `55b20e77eb9ca0df5a95b9e82c4fb815d3919a87`

## What was verified

1. **Source gate (`inspect_candidate.py`)** — verdict `candidate_for_qualification`, 0 reasons:
   - Pin is an ancestor of candidate.
   - All 321 reviewed pin-contract paths byte-identical at candidate.
   - Consumed crates (`kairo-ecs-types`, `core`, `state`, `rng`, `des`, `abm`, `arrow`, `arrow-io`, `calibration`, `cli`) unchanged.
   - Manifests, `Cargo.lock`, toolchain unchanged.
   - GPU availability source (`compute.rs`) unchanged.
   - Changed paths: 4 files under `crates/kairo-ecs-gpu/` only (additive numeric_batch module + tests).

2. **Rust consumer tests at candidate** — all passed:
   - `kairo-ecs-arrow`, `core`, `des`, `abm`, `state`, `rng`, `calibration`, `arrow-io`, `cli`, `gpu`.
   - Independent PyArrow IPC/Parquet fixture interop (`interop_v1`) passed.

3. **Packet rebind** — `.artifacts/packets/R2.1.source-candidate-selection.json` validates (`packet-check` → 0 errors).

## What is NOT claimed

- No owner has signed off. Captured owner logs are source inputs, not acceptance.
- No real Mac Metal kernel submission/readback receipt.
- No separate CUDA PC verification.
- No physically distinct Mac/NAS transport peer evidence.
- No R3 baseline comparison or rollback rehearsal.
- No pin advancement.

## Open gates for owners

| Owner | Required confirmation |
|---|---|
| 03 | Scheduler/DES/ABM/queue/allocation/cancellation/checkpoint lifecycle preserved (source unchanged) |
| 04 | Versioned telemetry schemas + actual IPC/Parquet interop preserved (source continuity ≠ execution) |
| 21 | Replay/seed/manifest/holdout semantics preserved; verification ≠ clinical validation |
| 22 | Native C5 workers/outputs/resumability preserved; toolchain 1.99.0 vs 1.99.1 distinction |
| 25 | Protected Rust/FFI/Arrow/host surfaces preserved; optional GPU public additions reviewed before release |
| 32 | New batch helpers treated as CPU/reference contracts; backend-unavailable + real-device gates retained |

## Alternatives held

- `d6ab1bd` / `87dabcc`: larger GPU changes + RealDevice availability variant + host-constructed device metadata → hold for separate review.
- Planning main `55b20e7`: divergent (273 reviewed paths absent, 34 changed) → hold for capability-preserving integration.

## Requested decision

Approve or reject candidate `8282b1ab` as the minimum bounded candidate for subsequent R2.2/R2.3/R3 qualification. Rejection must cite the specific missing capability and proposed bounded alternative.

## Evidence files (in worktree `careops-r21-20261021`)

- `conductor/evidence/r2.1-candidate-selection-20261021/source-gate-run-20261024.json`
- `conductor/evidence/r2.1-candidate-selection-20261021/source-gate-receipt-20261024.json`
- `conductor/evidence/r2.1-candidate-selection-20261021/rust-consumer-checks-20261024.json`
- `.artifacts/packets/R2.1.source-candidate-selection.json`
- `conductor/evidence/r2.1-candidate-selection-20261021/README.md` (original preparation)
PY
echo written