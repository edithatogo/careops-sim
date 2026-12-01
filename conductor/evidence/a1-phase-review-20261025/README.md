# A1 phase review — 25 October 2026

The raw logs listed below were local run artifacts and are absent from this checkout.
Their recorded paths, results and digests are retained.

## Decision

A1 (pathways, clinical progression and policy clocks) is accepted for this repository's synthetic implementation scope. A1.4 verifies the integrated A1.1–A1.3 evidence and compatibility gates. This is not clinical validation, empirical calibration, or acceptance of the full core-domain track.

## Reviewed work

- A1.1 established failing/negative cases for pathway progression, timing, stale events, ties, zero-target accounting, and analytic/time-varying controls. Its task acceptance is recorded in [A1.1 evidence](../a1.1-pathway-failing-cases-20261024/README.md).
- A1.2 added the bounded configurable pathway adapter while retaining the ED compatibility route. Its acceptance and evidence are in [A1.2 evidence](../a1.2-configurable-pathway-adapter-20261024/README.md).
- A1.3 added versioned urgency assessments, an append-only classification history, observed-only policy input, separate policy outputs, and explicit policy-clock lifecycle and reassessment semantics. Its independent task review found no remaining findings; see [A1.3 evidence](../a1.3-review-20261025/README.md).

The integrated A1.3 source commit is `f46b36907f7af97c6fb4e66dbc341faed6ecb540`, integrated at A1.4 base `4b170680d27c0aebb3a91fb304bb7e7c4c0ae858`.

## Verification

Commands ran in `${PRIVATE_HOME}/.codex/worktrees/a13-policy-clocks/careops-sim` using Rust 1.99.1 and repo-local Python 3.15.1.

| Check | Result | Evidence |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core -p careops-ed --target-dir .artifacts/a1.4-phase-review/target` | PASS; package suites completed successfully (286 passed, 0 failed) | Rust log (`.artifacts/a1.4-phase-review/rust-tests.log`), SHA-256 `20400263004eb84fdc14abedc6a2651132e64cfa4d3c2a7c6cfe4a0bee8ff007` |
| `.venv/bin/python -m unittest discover -s tests -v` | PASS; 709 tests | Python log (`.artifacts/a1.4-phase-review/python-harness.log`), SHA-256 `c97bf5278a64186038c5e544ccd3f11ce7c8659e5b9867cc99647b2a92128042` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check` on the four A1.3-owned Rust paths | PASS | Reproducible command recorded in the A1.4 packet |
| `.venv/bin/python tools/tasks.py build` and `tools/tasks.py check` | PASS; 387 task records, full coverage/prerequisites/DAG valid | Reproducible command recorded in the A1.4 packet |
| `.venv/bin/python tools/context.py check` | PASS; 24 tracks, 105 milestones, 1,869 local links, 0 errors | Reproducible command recorded in the A1.4 packet |
| `git diff --check` | PASS | A1.4 coordinator check |

### Python environment setup note

The initial full harness run failed because this worktree's Python 3.15.1 environment did not yet have the repository's schema-validation dependencies. Installed only the existing pinned, hash-checked lock with `uv pip install --python .venv/bin/python --require-hashes -r requirements-schema-validation.lock`, then reran the complete harness successfully. The resolved packages are recorded in `.artifacts/a1.4-phase-review/python-dependencies.txt`; no repository dependency declarations were changed.

A workspace-wide formatting check remains known to report pre-existing differences outside the A1.3 owned paths, as recorded by the A1.3 review. The A1 phase gate checks the changed paths and passes.

## Remaining work

A1 is accepted. A2 through A7 remain open with their explicit dependencies and acceptance gates. A2.1 is the next task; the parent track remains in progress.
