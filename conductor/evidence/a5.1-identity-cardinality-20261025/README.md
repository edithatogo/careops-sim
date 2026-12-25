# A5.1 — identity and relationship cardinality oracles

Status: A5.1 accepted as a test-side CC-01 oracle at CareOps commit
`06c5ff69f7de4cf457a7578fae9c2c338c038ef2`. The overall A5 phase and track
remain in progress. A5.2 must connect production behavior to these cases.

## Oracle scope

`relationship_contract_tests.rs` defines a small test-only identity registry.
It keeps synthetic person IDs, service episode IDs, typed relationship kinds,
birth records, and Kairos generational ECS handles separate. Cases cover
concurrent episodes and readmission under one person, duplicate episode/spawn
rejection without mutation, self/duplicate/cyclic relationship rejection,
one-to-many offspring links, independent offspring after parent exit/unlink,
vaginal and operative multiple births, and snapshot/restore of identity,
episode, relationship, birth and stream-association records. A fixture checks
that stable identity/stream labels do not change with insertion order or recycled
runtime handles.

This file is an oracle, not a production identity registry, entity adapter,
clinical lifecycle or public API. It does not prescribe a production ID
generation or RNG-stream derivation algorithm. Fetal-to-post-birth mapping,
split destinations and duplicate birth-message rejection remain A5.3 scope.

## Exact-head verification

Packet `A5.1.identity-cardinality` was bound at base
`d2864d05f2ab82cc52000b79c5d293f0b4c1e383`; `tools/tasks.py packet-check`
reported `errors: []` before source changes. Implementation commit:
`06c5ff69f7de4cf457a7578fae9c2c338c038ef2`. Exact-head review used Rust/Cargo
1.99.1 and the selected repository Python 3.15.1.

| Command | Result | Output SHA-256 |
|---|---|---|
| `rustup run 1.99.1 cargo test --locked -p careops-core --test relationship_contract_tests --target-dir .artifacts/a5.1-identity-cardinality/target` | 8 passed, 0 failed/ignored | `af90fe613aa5d38fe5700d329cb53fdff6d0f4c1aded06498751ead1d128befa` |
| `rustup run 1.99.1 rustfmt --edition 2024 --config skip_children=true --check crates/careops-core/tests/relationship_contract_tests.rs` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `git diff --check` | exit 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Exact-head logs are retained under `.artifacts/a5.1-identity-cardinality/`.
`relationship_contract_tests.rs` SHA-256:
`d241e15cf8c909d32481275088dee4f432c190b94bcfe39470eccdecf589d0ee`.
Frozen contract inputs and their hashes are recorded in the local bound packet
and `.artifacts/a5.1-identity-cardinality/result.json`. Kairos stayed at pin
`44261eb5cf8275f132f63a3396903d116d701dbe`; no upstream source changed.
`tools/tasks.py check` passed with 387 task records and a valid prerequisite
DAG. Repository-wide context integrity counted 24 tracks, 105 milestones and
1,948 links; it still reports seven unavailable ignored logs referenced by
accepted A1/A2 receipts. The A5.1 evidence link resolves, and those historical
logs were not reconstructed.

## Acceptance

The cases cover A5.1's declared identity/cardinality scope and detect duplicate,
cyclic, stale-handle aliasing and implicit-destruction errors in the oracle.
Acceptance is limited to test-side cases. Production relationships, event
integration, independent maternal/infant recovery and cross-adapter behavior
remain open for A5.2 and later tasks.
