# Transfer envelope and scheduler contract

Status: reviewed coordinator contract for A4.2 implementation. This is a
bounded, in-process synthetic contract; it does not define transport protocol,
clinical eligibility, network delivery, persistence service or operational
workflow.

## Envelope

Each version-1 `TransferEnvelope` contains:

- `schema_version`, exactly `1` for this implementation;
- stable `operation_id` identifying the logical transfer;
- `message_id` identifying one logical event within that operation;
- a strictly increasing per-operation `sequence`, starting at `1`;
- nondecreasing simulation `tick`; and
- one typed event payload.

The first event is `Request` and binds stable person/episode identifiers plus
origin, destination and explicit fallback service identifiers. IDs are opaque,
nonempty strings; these identifiers do not imply clinical eligibility or policy.
Each operation owns one transfer record. The registry permits separate
operations for one person/episode; cross-operation uniqueness is outside A4.2.

## State and ownership

The supported progression is Request → Offered → Reserved → Departing → InTransit
→ Arrived → HandoverComplete. Predeparture rejection, cancellation and expiry
are terminal at origin. Origin occupancy and clinical responsibility remain
until handover completes or a named fallback accepts a postdeparture rejection
or expiry. Reservation and physical destination occupancy are separate:
reservation begins at `Reserve`, remains through arrival, and becomes destination
occupancy only at `Handover`. The transport claim is held from `BeginDeparture`
through `Arrive`. Handover releases origin occupancy and transfers responsibility
to destination in the same scheduler operation.

An in-transit rejection or reservation expiry must atomically move the person and
responsibility to the explicit fallback and release origin, destination and
transport claims. No fallback is an invalid event; state and claims remain
unchanged. Expiry-at-arrival has an inclusive boundary: if `Arrive.tick >=
reservation_expires_at`, expiry wins and the person goes to fallback. An earlier
arrival may enter `Arrived`; responsibility and origin occupancy still wait for
handover. Cancellation is valid only before departure; afterward callers must
resolve to handover or explicit fallback.

## Ordering and logical idempotency

One mutable `TransferBook` is the authoritative scheduler boundary. Applying an
envelope is synchronous and atomic with validation. An exact repeat of a
previously applied `(operation_id, message_id)` returns `Duplicate` without a
second domain effect, including after later sequence numbers have been applied.
Reusing a message ID with different envelope contents is a conflict. A new
message must have exactly the next sequence and a tick not earlier than the
operation's last applied tick; gaps, stale sequence numbers and invalid
transitions have no effect and are reported as errors.

This provides idempotent logical effects inside the retained book state. It does
not promise network exactly-once delivery, durable external storage, or dedupe
after the book's state is discarded.

## Snapshot and restore

A versioned JSON snapshot preserves the book schema version, all active and
terminal transfer records, their resource/ownership state, sequence and tick
cursors, reservation deadlines, and applied envelopes needed for deduplication.
Restore rejects unsupported snapshot versions and invalid conservation state.
Round-trip/restart equivalence is required for state and duplicate outcomes.

## Acceptance scope

A4.2 tests cover repeated, reordered and delayed messages; cancellation after
reservation; inclusive expiry-at-arrival and expiry after departure; rejected
transfers after departure with/without fallback; ownership and resource release;
and snapshot/restart including duplicate-message recognition. Tests establish
only this synthetic in-process contract. ED compatibility and site-specific
workflow qualification remain separate.
