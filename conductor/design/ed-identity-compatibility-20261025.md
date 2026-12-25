# ED identity compatibility slice — 25 October 2026

## Contract

The existing ED scenario schema v1 keeps its `patient_id` string unchanged.
At the `run_scenario` boundary, the compatibility adapter maps each legacy value
to a stable Core `PersonId`, an `EncounterId` carrying the same legacy value,
and one typed encounter `ServiceEpisodeId`. The typed episode is registered as
`ServiceEpisodeKind::Encounter`; it closes when the existing ED work item
completes. The person remains active because completing this synthetic ED work
item is not a population exit.

The mapping is built only after the existing scenario validation succeeds and
rejects duplicate or invalid legacy IDs before registry mutation. Runtime ECS
handles and sorted vector positions remain transient scheduler mechanics. The
version-1 input and output `patient_id` fields remain byte-compatible.

## Schema migration decision

This slice makes no wire-schema migration. Version 1 stays the accepted input
and result schema, and existing examples remain unchanged. If a later ED schema
needs separate `person_id`, `encounter_id`, referral/admission IDs, or identity
provenance, it must use a new schema version with an explicit v1 reader or a
documented compatibility window. The adapter is not permission to infer such
identifiers from real records or to change clinical/site policy.

## Boundary

This is the first reviewed A6.1 slice. It does not complete ED-to-ward/community
composition, transfer behavior, replication/recovery equivalence, empirical or
clinical validation, hosted CI, stable public API qualification, or release
acceptance. Those gates remain in A6.2–A6.4 and the separate track criteria.
