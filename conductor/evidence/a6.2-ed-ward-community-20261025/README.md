# A6.2 ED to ward to community fixture — 25 October 2026

## Accepted scope

A6.2 is accepted for one bounded synthetic integration fixture at CareOps source
commit `85916b0eb4a8b7ec474ec578983ee316b43e1fdd`. The new test calls the existing
ED pathway and disposition runner, ED boarding endpoint projection, and Core
ward/community boundary and transfer APIs in one deterministic test process. No
production source, schema, dependency or Kairos code changed. See
[`a6_2_ed_ward_community_tests.rs`](../../../crates/careops-ed/tests/a6_2_ed_ward_community_tests.rs).

The fixture demonstrates these boundaries:

- ED treatment readiness at tick 4, delayed ward offer at tick 8, and transfer
  completion at tick 10;
- a distinct synthetic ward admission episode for the same stable patient ID;
- community readiness at tick 12, delayed destination availability at tick 18,
  and handover at tick 20, with origin occupancy and accountability retained to
  handover;
- rejected transfer offers and withdrawn/expired ED bed offers do not become
  successful handovers;
- cancellation while reserved and before departure releases destination and
  transport claims while retaining the origin location;
- unavailable community placement and horizon end during transit preserve the
  waiting/in-transit state, origin responsibility and occupancy, and unfinished
  boundary quantities.

Here, delayed discharge means synthetic clinical readiness preceding downstream
community place availability. Cancellation is bounded to the reserved,
pre-departure state supported by the current Core transfer contract. The fixture
sequences existing APIs; it is not a production-wide global event scheduler,
full ward/community model, or evidence of clinical/site policy. A6.3 replication,
stream noninterference and interruption/recovery checks, and A6.4 phase review
remain open. No empirical, clinical, operational, hosted-CI, stable-public-API
or release qualification is claimed.

## Review and verification

The source-diff review found no actionable issues. Final checks ran at exact source
HEAD `85916b0eb4a8b7ec474ec578983ee316b43e1fdd`, in
`${PRIVATE_HOME}/.codex/worktrees/a52-review-fixes/careops-sim`, using Rust
`1.99.1` selected through rustup:

- `rustup run 1.99.1 cargo test --locked -j 1 -p careops-ed --test a6_2_ed_ward_community_tests` — 1 passed, 0 failed.
- `rustfmt --edition 2024 --config skip_children=true --check crates/careops-ed/tests/a6_2_ed_ward_community_tests.rs` — passed.
- `git diff --check` — passed.
- `python3.15 tools/tasks.py check` — passed, 387 task records; DAG and prerequisite integrity valid.

Focused test transcript SHA-256: `feb7cc1386a2f01964b67e80acdc73269a500f03c9351142c6a948dcabc40a81`.
The packet was bound to base `09f8a05865b4981e99a4fab17d44c50bcdc5711c`; its
SHA-256 is recorded in the local `.artifacts/packets/A6.2.ed-ward-community.json`.
The focused test log is ignored local evidence under
`.artifacts/a6.2-ed-ward-community/`, not a checked-in runtime artifact.
