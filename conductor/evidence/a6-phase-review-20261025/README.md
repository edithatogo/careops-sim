# A6 phase review — 25 October 2026

## Review decision

A6.1–A6.3 are accepted together for the recorded bounded synthetic scope at
CareOps source HEAD `eeb6fc2bf7856b664759d39b35e5fa294e208cbe`. The phase source
diff from A5 review head `e82e3db481fc02221900abdedc4b6eafbdfe5e6d` covered five
files and 805 insertions / 4 deletions. It was reviewed in file-level chunks.
No actionable findings remain.

The phase acceptance joins:

- A6.1's private identity compatibility adapter, unchanged v1 schemas and four
  byte-parity fixture outputs, as recorded at `0b1eed9` in the [A6.1 receipt](../a6.1-ed-compatibility-20261025/README.md);
- A6.2's deterministic ED, ward and community boundary fixture, including
  rejection/expiry, pre-departure cancellation, delayed destination availability
  and horizon censoring, at `85916b0` in the [A6.2 receipt](../a6.2-ed-ward-community-20261025/README.md);
- A6.3's conservation, stable seed/stream isolation, 1/2/4 worker equivalence and
  actual interrupted-run checkpoint recovery at `eeb6fc2` in the [A6.3 receipt](../a6.3-ed-replication-recovery-20261025/README.md).

A6.2 and A6.3 add tests only. The ED production adapter introduced in A6.1 was
not changed by later A6 work. Earlier byte-parity evidence therefore remains
applicable; the current phase review reran the focused v1 identity and replay
tests alongside the new composition and recovery tests.

## Exact-head verification

The phase checks ran at review HEAD
`53ccb7ffa35eb1a554f58df40b2aaeb99e54ee23` in
`${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`, using Rust
`1.99.1` (`58cf8f9c3`, selected through rustup):

- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --lib identity_adapter::tests` — 3 passed.
- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test a6_1_identity_compatibility_tests` — 1 passed across four fixtures.
- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test c63_compatibility_replay_performance test_deterministic_replay_and_worker_concurrency` — 1 passed.
- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test a6_2_ed_ward_community_tests` — 1 passed.
- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test a6_3_replication_recovery_tests` — 1 passed.
- Targeted rustfmt check over the A6.1 adapter and all three A6 integration tests — passed.
- `git diff --check e82e3db481fc02221900abdedc4b6eafbdfe5e6d..HEAD` — passed.
- `python3.15 tools/tasks.py check` — passed; 387 task records and prerequisites are valid.

The A6.1 receipt retains exact output hashes for the four unchanged v1 fixture
replays. No full package suite, clinical/empirical validation, second-domain
consumer, operational acceptance, hosted CI, stable public API, release or PDES
partitioning is claimed.

The repository context checker still reports 17 previously observed issues:
the pinned Conductor submodule is uninitialized in this worktree, and historical
A1/A2/A3 ignored test logs are unavailable. No A6 evidence link is among those
errors. These are recorded context-integrity limits, not passing runtime evidence.
The workspace-wide Rust formatting command also reports pre-existing formatting
differences in untouched files; all A6 source files pass their targeted format
check.

Focused phase log: `.artifacts/a6.4-phase-review/focused.log`, SHA-256
`0cf2d7de207032f3119d9d964f24fe06694c1fb532509e1b8d47d6557f110126`.

## Remaining dependency

A6 is complete for its bounded synthetic scope. A7.1 cannot be accepted until
Birthing-suite B7.4 is complete; B7.4 depends on B7.3, which follows B7.1–B7.2
and earlier birthing phases. This review does not qualify reusable cross-service
contracts before that evidence join. Clinical, operational, hosted-CI, stable
public API and release gates remain separate.
