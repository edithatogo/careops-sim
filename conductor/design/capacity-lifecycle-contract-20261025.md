# Capacity calendars and lifecycle contract for A2.3

**Status:** coordinator-reviewed implementation contract, 25 October 2026. Synthetic and adapter-neutral; not a site schedule, staffing policy or public data schema.

**Basis:** CC-05 in [cross-service composition contracts](composition-contracts-20261020.md), the [A2.2 capacity contract](capacity-core-contract-20261025.md), and the [A2.1 oracle cases](../evidence/a2.1-capacity-cases-20261025/README.md).

## Calendar intervals

- A `CapacityCalendar` contains per-resource, half-open absolute tick intervals `[start, end)`. The time unit and tick origin come from the enclosing simulation run; calendars do not create another clock.
- Intervals for one resource are sorted and non-overlapping. Invalid IDs, empty intervals, overlaps, and closed intervals without a nonempty reason are rejected.
- Each interval is `Open`, `Closed(reason)`, or `Unknown(reason)`. A gap, missing resource schedule, or unknown interval never means open. A caller may query status at a tick without mutating the snapshot.
- Calendar status controls admission of new work only. A resource already `Reserved` or `Occupied` remains in that state when a closure or maintenance interval starts. No active work is evicted or silently completed. If active work ends during a closure, the next supplied snapshot must remain unavailable for new work until the known closed interval ends.
- `Cleaning` is an operational resource state, not spare open capacity. It stays ineligible for new work until a later explicit snapshot reports an operational state that permits it. This contract does not schedule work completion or invent a cleaning duration.
- Maintenance is a reasoned `Closed` interval. Unavailable/unknown capacity remains distinct from demand: this module reports resource state and calendar availability; it does not derive demand from a zero availability count or store demand as capacity.

## Effective new-work eligibility

A resource can be returned by `available_resources_at(requirements, tick, calendar)` only when its snapshot state is `Open`, the matching calendar interval is `Open`, and its opaque capabilities contain every requested capability. `Reserved`, `Occupied`, `Cleaning`, `Unavailable`, `Closed`, and `Unknown` resources are excluded for new work. This query does not reserve or allocate anything; A3 owns claims and contention.

## Explicit offset adapter boundary

The core accepts only adapter-resolved UTC/absolute instants and explicit offsets for local display. For the A2.1 fixture, local minute is the checked sum of UTC minute and supplied offset; retain the UTC instant so a repeated local minute remains distinguishable. The core does not parse zone IDs, load timezone databases, resolve nonexistent local wall times, or select a gap/fold policy.

## Scope boundaries

A2.3 qualifies closures, maintenance windows, cleaning state, half-open interval boundaries, missing/unknown coverage, DST offset examples and no-eviction behavior using synthetic cases. It adds no scheduled mutation side effects and does not allocate staff/equipment bundles. A2.4 remains the phase review. Real recurrence/timezone resolution, staff calendars and allocation leases remain later independently reviewed work.
