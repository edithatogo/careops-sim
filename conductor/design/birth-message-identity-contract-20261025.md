# Birth message and post-birth identity contract

Status: A5.3 coordinator-frozen synthetic CareOps contract, 25 October 2026.
This extends the A5.2 person/episode identity API. It does not change Kairos.

## Birth message identity

- `BirthMessageId` is a caller-supplied, nonempty stable identifier for one
  logical birth message. It is distinct from person, episode, transfer and
  runtime entity identifiers.
- `PersonEpisodeRegistry::record_birth_message` accepts the message ID, an
  existing parent person, a route and a nonempty batch of unique infant seeds.
  A message ID already present in any historical birth record is rejected,
  even if the replay carries identical or different content. This contract is
  rejection, not idempotent success.
- Validation and creation are atomic: a rejected call changes no person,
  relationship, birth record or message-ID history. A failed call does not
  reserve its message ID.
- The existing `record_birth` API remains available for callers without a
  message identity and does not create a message receipt.

## Snapshot compatibility

- New identity snapshots use schema version 2 and persist the optional message
  ID on the historical birth record, so duplicate rejection survives restore.
- Version 1 snapshots remain readable. Their birth records have no message ID;
  restoring one and serializing it produces version 2. Existing identity,
  lifecycle, relationship and accounting validation still applies.
- Restore rejects duplicate nonempty birth message IDs as invalid history.

## Multiple people and destinations

- One accepted birth message may create multiple distinct post-birth person IDs.
  Each infant keeps its own person and episode lifecycle.
- Destinations remain separate transfer operations keyed to each person and
  episode. This contract does not add a destination field to birth accounting,
  infer a destination from birth order, or require all people in a birth batch
  to share one destination. Tests use generic service IDs to verify two people
  can be routed to distinct destinations through the existing transfer book.
- No fetal identity, fetal entity or in-utero state is currently modeled in
  CareOps Core or a birthing simulator in this repository. The conditional
  fetal-to-post-birth mapping is therefore not applicable to this A5.3 slice;
  it must be contracted separately if a later domain model introduces fetal
  identities.

No maternal terminology, fetal model, clinical destination policy or delivery
workflow is added to Kairos. These are synthetic identity and message-accounting
semantics, not clinical policy, operational qualification or a stable public API.
