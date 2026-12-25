# Person, episode and relationship identity contract

Status: accepted for test-side A5.1 contract-oracle coverage at `5e0817c`. This
contract freezes semantics for the current A44 source line; it does not define a
public production API.

## Identity

- A person has one stable longitudinal identity across service episodes.
- A referral, encounter, admission or transfer has a distinct typed episode or
  operation identity. Readmission opens another episode for the same person;
  concurrent episodes remain distinguishable.
- A Kairos ECS `EntityId` is a runtime handle, not a person or episode identity.
  Recycled indices and restored runtime handles must not alias longitudinal
  records.
- Stable person identity maps to a stable named random stream independent of
  insertion order and ECS handle allocation. Worker-scheduling invariance is
  outside this A5.1 oracle.

## Relationships and lifetime

- Relationships are explicit, typed, directed links between existing people.
  One person may have multiple dependents. Self-links, duplicate links and
  cycles are rejected without partial mutation.
- Removing a relationship or ending a parent's episode does not destroy or
  deactivate a surviving dependent, nor close the dependent's episodes.
  Relationship ownership and entity destruction policy are separate concerns.

## Birth and restore

- Vaginal and operative delivery are distinct domain values. A multiple birth
  records distinct infant identities and parent links as one atomic operation.
  Empty births, duplicate people and invalid batches leave no partial records.
- Snapshot/restore preserves person and episode identities, typed links, birth
  records and stream labels. Runtime ECS handles may be newly allocated after
  restore.
- This contract does not model fetal identity or post-birth mapping, clinical
  outcomes, maternal policy, durable external persistence or deployment.
