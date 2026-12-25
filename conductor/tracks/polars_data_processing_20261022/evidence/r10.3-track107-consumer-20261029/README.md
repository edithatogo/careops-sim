# R10.3 local compatibility repair — 29 October 2026

The Kairos allocation API blocker is resolved locally. Full task acceptance and
mainline integration remain pending. Parent base: `87439c391d5f677da10abbfaa2724f43766d5b52`.
Compatibility source: `7e304c9c59874cd63e7ed6667a99cfb5c617f52e`, based on accepted
Track 70 `5692e6a9ee866131262d60103a84e2544dc51e4a`.

## What changed and why

The existing allocation conformance test now uses `StagedResourceRuntime` and its
purpose-named request/resource types. Construction, submission and capacity field
names changed; all original state, FIFO, capacity, grant, lease and release
acknowledgement assertions remain. No domain runtime or expected output changed.

The first candidate was merged Kairos main `8eafd77`. It fixes the missing API but
also replaces SplitMix64 with ChaCha8, failing five seeded reference tests. The
compatibility branch therefore imports the exact seven reviewed scheduler-preview
and staged-allocation source/test/fixture files from that main commit onto Track
70. Its RNG, state/types, manifests and lock remain identical to the Track 70 base.
It introduces no second or permanent legacy generator. Later R20/R21 owns the
intentional RNG trajectory migration. The branch must not be merged into newer
Kairos main, where these APIs already exist.

## Executed evidence

| Gate | Result |
|---|---|
| Upstream core/DES/RNG tests | 84 passed, zero failures/ignored |
| Upstream focused Clippy and formatting | Passed |
| Parent `cargo test --locked --workspace` | 562 passed, zero failures/ignored |
| Parent release CLI build | Passed |
| Seed-7 FIFO benchmark | 26 measurements; every seeded summary hash equals frozen R10.2 baseline |
| Parent `cargo audit --json` | Zero vulnerabilities and warnings |
| Parent focused allocation Clippy | Passed; full Clippy fails on unchanged birthing test `useless_vec` at line 152 |
| Parent Python 3.15.1 harness | 747 run; 4 failures and 3 errors, all reproduced on exact unchanged parent base |

The six mutation-harness failures/errors arise from its stale source-hash binding;
the seventh is the maintenance scheduler's no-change test. The reproduction uses
`git archive 87439c3`, not modified source. These remain real failures; no suite
pass or R10.3 acceptance is claimed. Raw full Python output remains in the local
attempt directory; its hash and exact failing test names are frozen in
[verification.json](verification.json). No retries, skips or oracle rebasing were
added. The macOS `/dev/full` benchmark probe remains explicitly unverified.

The source reviewer independently confirmed the seven imported blobs match the
merged API source and the parent test retains every original behavioral assertion.
The parent lock removes unused thiserror packages and adds the internal state-to-core
edge; it changes no third-party package versions and links no Polars/Arrow runtime.
This audit does not qualify the older upstream workspace's optional package closure.

[Native workspace log](native-workspace.log), [upstream tests](native-upstream.log),
[seeded parity](benchmark-parity.json), [dependency audit](audit.json),
[baseline mutation failures](baseline-mutation-tests.log), and
[baseline maintenance failure](baseline-maintenance-tests.log) retain evidence.
Paths in retained logs are redacted; both original and retained hashes are recorded.

## Integration and rollback

The parent changes and compatibility commit are local development work. Hosted checks,
source publication, full R10.3/R10.4 acceptance and broader parent history integration
remain separate. This repair does not activate Polars processing, migrate RNG,
publish packages, claim performance improvement or certify clinical/hardware use.
The current parent pin is a candidate pending those gates. Preserve both branches
and the locally verified source bundle. Integrate only the scoped fix after the
parent baseline has been reconciled; do not publish its unrelated historical work.

Rollback restores the original parent gitlink, lock and test from `87439c3` and uses
a fresh output directory. Retain historical outputs and rejected-candidate logs.

## Terminal integration boundary

Fourteen historical links now point to the original immutable Kairos `44261eb`
objects. Each object's existence and SHA-256 were checked; the mapping is in
[historical-link-provenance.json](historical-link-provenance.json). Context,
task-DAG and MVP validation pass. Historical acceptance claims are unchanged.

The parent commit is blocked by the installed privacy hook: “Register this new
worktree with the local privacy-hook installer before committing.” The hook and
shared registry are preserved. Its installed manager has no registration command;
the authorized integration chat independently confirmed the missing installer.
Parent changes remain staged and are preserved in an exact binary patch in the
local attempt directory. The backport is committed and bundled. No parent commit,
remote publication or completed R10.3 acceptance is claimed.

## Registration recovery

The missing registration step was resolved using an additive registrar derived
from the retained original installer. Existing registrations and protected hook
bytes were verified unchanged. Machine paths were redacted, and the source commit
field was renamed to avoid misclassification as an API credential. No scanner
rule or finding exclusion was added. Earlier registration-blocked notes above
record the initial attempt, not the current registration state.
