# Minimal ward/community boundary contract

Status: reviewed coordinator contract for A4.3. This is a deterministic
synthetic fixture over the A4.2 in-process transfer book. It does not assert
clinical discharge policy, site eligibility, transport dispatch practice or
observed hospital performance.

## Inputs and event timing

One `BoundaryScenario` identifies a person/episode, origin, destination and
optional fallback; supplies an explicit clinical-readiness tick, an optional
destination-available tick, a positive transport delay and a finite observation
horizon. Readiness is a domain input and is not inferred from destination or
transport availability.

At clinical readiness, the fixture records Request and Offer. It reserves the
destination only at `max(readiness_tick, destination_available_tick)`, when a
place exists by the horizon. If no destination is available by the horizon, the
transfer remains Offered, the person remains at the origin, and no departure or
destination reservation is fabricated. When a place is available, the fixture
starts departure at the reservation tick and schedules arrival after the
configured transport delay. Reservation expiry is set beyond the finite
observation horizon, so this fixture isolates availability and delay; expiry
semantics are tested by A4.2.

All same-tick logical events are applied in the declared order Reserve,
BeginDeparture, Depart, Arrive, Handover. If arrival is beyond the horizon, the
observed transfer remains InTransit. If arrival is within the horizon, handover
completes at arrival. The A4.2 book retains origin occupancy and accountability
through travel until handover.

## Outcomes and feedback

The result reports clinical readiness, actual departure/arrival/handover if
observed, transfer state at the horizon, destination reservation/occupancy,
origin occupancy/accountability, ready-to-departure boarding ticks, and origin
occupancy ticks from readiness through handover or the observation horizon.
These are distinct durations: a ready patient can remain boarding while awaiting
a destination, and origin occupancy can continue after departure during transit.
No destination before the horizon means boarding feedback continues to the
horizon and origin occupancy is retained.

## Acceptance cases

Tests use at least two deterministic cases: a ward place that becomes available
after readiness with a nonzero transport delay, and a community place unavailable
by the horizon. Negative cases cover zero transport delay, impossible clock
ordering, and the rule that no destination reservation or departure occurs
before availability. The model composes with A4.2 without changing its envelope
contract or claiming clinical or operational acceptance.
