# Core capacity contract for A2.2

**Status:** coordinator-reviewed implementation contract, 25 October 2026. This is a synthetic reusable runtime contract, not a stable external API, a site-capacity assertion, or an ED schema migration.

**Basis:** CC-05 in [cross-service composition contracts](composition-contracts-20261020.md) and the [A2.1 capacity/calendar oracle cases](../evidence/a2.1-capacity-cases-20261025/README.md). The CareOps site profile remains a clinical/site-level input and does not become this neutral runtime object.

## Concepts

1. A `CapacityResource` is one physical, uniquely identified unit. It has an opaque, nonempty `resource_id`, a set of neutral capability identifiers, and exactly one operational state at a snapshot: `Open`, `Reserved`, `Occupied`, `Cleaning`, or `Unavailable`.
2. Equipment suitability is expressed as capabilities on a resource. Capability names remain opaque to core; the core does not define clinical categories or infer capabilities from a resource's display name. Multiple equipment requirements are a set-subset match.
3. Staffing is represented separately by a named `StaffPool` with opaque capabilities and a nonnegative staffed-unit count. It is not folded into physical-resource count or state totals. A pool may be referenced by multiple resource requests; shared-pool claims, assignment, reservation and contention resolution belong to the later A3 allocation contract.
4. The snapshot/inventory rejects empty or whitespace-padded identifiers and duplicate resource or staff-pool IDs. Zero staffed units is valid and means no staff supply in that pool. No synthetic staffing defaults are introduced.
5. A capability match is a pure set relation. `Open` filtering is a separate query over operational state. Matching never allocates, reserves, prioritises, interrupts, or mutates a resource or staff pool.
6. Physical resource state counts conserve assets: every resource appears once in a snapshot and in one operational state. Equipment-capability and staff-pool counts are separate overlays and must not be added to or subtracted from physical-resource totals. The model does not assert that total staffing equals room count.

## Time and migration boundary

A2.2 does not parse local wall-clock schedules or embed a timezone database. Calendar conversion remains an adapter concern: input to runtime scheduling must already be an explicit absolute/UTC instant with the corresponding offset when local display is needed. A2.3 consumes the A2.1 spring-gap/fall-fold cases and verifies that adapters preserve distinct UTC instants across repeated wall-clock minutes. No ambiguous/nonexistent local-time resolution policy is chosen here.

The implementation is additive under `careops-core`; it does not change `careops-ed` `ScenarioConfig`, the accepted P0 capacity/location schema, site-profile defaults, Kairos APIs, or public output schemas. Existing ED behavior remains covered by the A2.2 package regression gate.

## Deferred semantics

- Closure, maintenance, cleaning transitions, turnover and changes while a resource is active belong to A2.3.
- Allocation leases, shared-staff claims, request ordering, contention, rollback and interruption belong to A3.
- Local-calendar recurrence, timezone database versions, and daylight-saving gap/fold resolution belong to a separately versioned adapter contract if a concrete consumer requires them.

These boundaries keep A2.2 descriptive and queryable; no staffing allocator or clinical policy is inferred from a capability match.
