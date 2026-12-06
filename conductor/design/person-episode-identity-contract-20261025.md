# Person, episode and relationship API contract

Status: A5.2 implementation contract, frozen for the CareOps core slice at
planning commit `e0d148940709aff217f4ab596c459f03b625f50b`. It implements the
synthetic CC-01 semantics and accepted A5.1 cases; it does not change Kairos.

## Identity boundaries

- `PersonId` is an opaque, nonempty, stable longitudinal identifier. It is
  caller supplied; this slice does not prescribe how IDs are generated.
- `ServiceEpisodeId` is a distinct opaque identifier. One person may own multiple
  concurrent or sequential episodes. Closing an episode preserves its record;
  readmission opens a new episode for the same person.
- Referral, encounter, admission and transfer identifiers remain distinct
  types at adapter boundaries. This registry does not replace the existing
  versioned transfer envelope or change its serialized string fields.
- Kairos `EntityId` (index plus generation) is a runtime handle and has no
  implicit conversion to or from `PersonId` or `ServiceEpisodeId`.
- A person record receives an explicit stable person-stream namespace from its
  caller. The registry preserves it; it does not derive streams from handles or
  insertion order.

## Registry behavior

`PersonEpisodeRegistry` stores people, service episodes, directed typed
relationships, birth records and person lifecycle state. It exposes read-only
queries plus validated operations for external entry, atomic birth batches,
episode open/close, relationship link/unlink, population exit and death.

- Entry creates one active person with `origin = Entry`; birth atomically creates
  one or more distinct active people with `origin = Birth` and links each to the
  existing parent using `ParentOf`. Birth route is explicit (`Vaginal` or
  `Operative`). Empty batches, duplicate person IDs, duplicate IDs within a
  batch and unknown parents fail without partial mutation.
- Episode open requires an existing active person and a previously unused
  `ServiceEpisodeId`. Closing an episode affects only that episode. A person may
  have several active episodes, and closing one permits a later episode under
  the same person identity.
- Relationship endpoints must exist. Links are typed and directed; self-links,
  duplicate links and cycles are rejected without mutation. Unlink removes only
  the selected edge. Removing an edge never deletes or changes a person or
  episode.
- `Exit` changes only the named active person to `Exited`; `Death` changes only
  the named active person to terminal `Deceased`. Neither action cascades across
  relationships. Exited/deceased records, episodes and relationships remain
  queryable for accounting. New episodes require an active person.
- Population accounting conserves every created person:
  `created = active + exited + deceased`. Entry and birth totals are separate;
  births count people, while birth records preserve batch/route cardinality.
- Versioned JSON snapshots round-trip identity, stream namespace, episode,
  relationship, birth and lifecycle records. Restore validates uniqueness,
  referential integrity, acyclic links, and population conservation before
  returning a registry.

These are synthetic accounting semantics, not clinical death/discharge policy.
No person is implicitly created by a recycled ECS handle, relationship edit,
episode operation or transfer message.

## Adapter boundary and A5.2 acceptance

The neutral core API treats a stable `PersonId` independently of `EntityId`.
The ED adapter may map its existing synthetic `PatientWorkItem.patient_id` to a
stable person ID and an episode ID without changing the ED input/output schema or
defaults. A clinical adapter test must keep two people and their episodes
independent through closure/exit; a parent exit cannot remove an infant. Kairos
relationship/lifecycle mechanics, fetal-to-post-birth mapping, split
destinations, duplicate birth-message handling and observed clinical policy are
not added here; A5.3 owns the birth-message qualification and A6/A7 own composed
consumer gates.

The implementation must pass the accepted A5.1 test-side cases, production
registry tests for atomic failure/conservation/snapshot restore, and targeted ED
adapter compatibility tests. Stable public API or clinical/operational
qualification is not implied.
