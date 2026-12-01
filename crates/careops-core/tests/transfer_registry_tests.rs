use careops_core::registry::transfer::{
    ApplyOutcome, TransferBook, TransferEnvelope, TransferError, TransferEvent, TransferLocation,
    TransferState, TRANSFER_ENVELOPE_VERSION,
};

fn envelope(
    operation: &str,
    message: &str,
    sequence: u64,
    tick: u64,
    event: TransferEvent,
) -> TransferEnvelope {
    TransferEnvelope {
        schema_version: TRANSFER_ENVELOPE_VERSION,
        operation_id: operation.into(),
        message_id: message.into(),
        sequence,
        tick,
        event,
    }
}

fn request(operation: &str, fallback: Option<&str>) -> TransferEnvelope {
    envelope(
        operation,
        "request-1",
        1,
        0,
        TransferEvent::Request {
            person_id: "person-1".into(),
            episode_id: "episode-1".into(),
            origin_id: "origin".into(),
            destination_id: "destination".into(),
            fallback_service_id: fallback.map(str::to_owned),
        },
    )
}

fn apply(
    book: &mut TransferBook,
    op: &str,
    message: &str,
    seq: u64,
    tick: u64,
    event: TransferEvent,
) {
    book.apply(envelope(op, message, seq, tick, event)).unwrap();
}

fn begin_transit(book: &mut TransferBook, op: &str, fallback: Option<&str>, expires_at: u64) {
    assert_eq!(
        book.apply(request(op, fallback)).unwrap(),
        ApplyOutcome::Applied(TransferState::Requested)
    );
    apply(book, op, "offer-2", 2, 1, TransferEvent::Offer);
    apply(
        book,
        op,
        "reserve-3",
        3,
        2,
        TransferEvent::Reserve { expires_at },
    );
    apply(book, op, "departing-4", 4, 3, TransferEvent::BeginDeparture);
    apply(book, op, "depart-5", 5, 4, TransferEvent::Depart);
}

#[test]
fn full_lifecycle_transfers_ownership_only_at_handover() {
    let mut book = TransferBook::default();
    begin_transit(&mut book, "op-1", Some("fallback"), 20);
    let transit = book.record("op-1").unwrap();
    assert_eq!(transit.location, TransferLocation::Transport);
    assert_eq!(transit.accountable_service_id, "origin");
    assert!(transit.origin_occupied && transit.destination_reserved && transit.transport_claimed);
    assert!(!transit.destination_occupied);

    apply(
        &mut book,
        "op-1",
        "arrive-6",
        6,
        5,
        TransferEvent::Arrive {
            fallback_service_id: None,
        },
    );
    let arrived = book.record("op-1").unwrap();
    assert_eq!(arrived.state, TransferState::Arrived);
    assert_eq!(arrived.location, TransferLocation::Destination);
    assert_eq!(arrived.accountable_service_id, "origin");
    assert!(arrived.origin_occupied && arrived.destination_reserved);
    assert!(!arrived.destination_occupied && !arrived.transport_claimed);

    apply(
        &mut book,
        "op-1",
        "handover-7",
        7,
        6,
        TransferEvent::Handover,
    );
    let complete = book.record("op-1").unwrap();
    assert_eq!(complete.state, TransferState::HandoverComplete);
    assert_eq!(complete.accountable_service_id, "destination");
    assert!(!complete.origin_occupied && !complete.destination_reserved);
    assert!(complete.destination_occupied);
}

#[test]
fn duplicate_old_message_is_idempotent_and_reordered_or_conflicting_messages_do_not_mutate() {
    let mut book = TransferBook::default();
    let request = request("op-1", Some("fallback"));
    book.apply(request.clone()).unwrap();
    let gap = envelope("op-1", "offer-3", 3, 2, TransferEvent::Offer);
    assert_eq!(
        book.apply(gap),
        Err(TransferError::OutOfOrder {
            expected: 2,
            received: 3
        })
    );

    let offer = envelope("op-1", "offer-2", 2, 1, TransferEvent::Offer);
    book.apply(offer.clone()).unwrap();
    apply(
        &mut book,
        "op-1",
        "reserve-3",
        3,
        2,
        TransferEvent::Reserve { expires_at: 12 },
    );
    assert_eq!(
        book.apply(offer.clone()).unwrap(),
        ApplyOutcome::Duplicate(TransferState::Reserved)
    );
    assert_eq!(book.record("op-1").unwrap().last_sequence(), 3);

    let conflict = envelope(
        "op-1",
        "offer-2",
        2,
        1,
        TransferEvent::Reserve { expires_at: 12 },
    );
    assert_eq!(
        book.apply(conflict),
        Err(TransferError::DuplicateMessageConflict("offer-2".into()))
    );
    assert_eq!(book.record("op-1").unwrap().last_sequence(), 3);

    let delayed_unknown = envelope("op-1", "late-2", 2, 1, TransferEvent::Offer);
    assert_eq!(
        book.apply(delayed_unknown),
        Err(TransferError::OutOfOrder {
            expected: 4,
            received: 2
        })
    );
    assert_eq!(book.record("op-1").unwrap().state, TransferState::Reserved);
    let tick_regression = envelope("op-1", "departing-4", 4, 1, TransferEvent::BeginDeparture);
    assert_eq!(
        book.apply(tick_regression),
        Err(TransferError::TickRegression {
            last: 2,
            received: 1
        })
    );
    assert_eq!(book.record("op-1").unwrap().last_sequence(), 3);
    assert_eq!(
        book.apply(request).unwrap(),
        ApplyOutcome::Duplicate(TransferState::Reserved)
    );
}

#[test]
fn cancellation_after_reservation_releases_destination_but_retains_origin() {
    let mut book = TransferBook::default();
    book.apply(request("op-1", Some("fallback"))).unwrap();
    apply(&mut book, "op-1", "offer-2", 2, 1, TransferEvent::Offer);
    apply(
        &mut book,
        "op-1",
        "reserve-3",
        3,
        2,
        TransferEvent::Reserve { expires_at: 20 },
    );
    apply(&mut book, "op-1", "cancel-4", 4, 3, TransferEvent::Cancel);
    let record = book.record("op-1").unwrap();
    assert_eq!(record.state, TransferState::Cancelled);
    assert_eq!(record.location, TransferLocation::Origin);
    assert_eq!(record.accountable_service_id, "origin");
    assert!(record.origin_occupied);
    assert!(
        !record.destination_reserved && !record.destination_occupied && !record.transport_claimed
    );
}

#[test]
fn reservation_deadline_wins_before_departure_and_early_expiry_is_rejected() {
    let mut book = TransferBook::default();
    book.apply(request("op-1", Some("fallback"))).unwrap();
    apply(&mut book, "op-1", "offer-2", 2, 1, TransferEvent::Offer);
    apply(
        &mut book,
        "op-1",
        "reserve-3",
        3,
        2,
        TransferEvent::Reserve { expires_at: 5 },
    );
    assert_eq!(
        book.apply(envelope(
            "op-1",
            "early-expire-4",
            4,
            3,
            TransferEvent::Expire {
                fallback_service_id: None
            }
        )),
        Err(TransferError::ExpiryBeforeDeadline)
    );
    assert_eq!(book.record("op-1").unwrap().state, TransferState::Reserved);
    assert_eq!(
        book.apply(envelope(
            "op-1",
            "depart-4",
            4,
            5,
            TransferEvent::BeginDeparture
        ))
        .unwrap(),
        ApplyOutcome::Applied(TransferState::Expired)
    );
    let expired = book.record("op-1").unwrap();
    assert_eq!(expired.location, TransferLocation::Origin);
    assert_eq!(expired.accountable_service_id, "origin");
    assert!(expired.origin_occupied);
    assert!(!expired.destination_reserved && !expired.transport_claimed);
}

#[test]
fn rejection_at_reservation_deadline_uses_its_explicit_fallback() {
    let mut book = TransferBook::default();
    begin_transit(&mut book, "op-1", None, 10);
    apply(
        &mut book,
        "op-1",
        "reject-6",
        6,
        10,
        TransferEvent::Reject {
            fallback_service_id: Some("fallback-at-reject".into()),
        },
    );
    let record = book.record("op-1").unwrap();
    assert_eq!(record.state, TransferState::Expired);
    assert_eq!(record.location, TransferLocation::Fallback);
    assert_eq!(record.accountable_service_id, "fallback-at-reject");
    assert!(!record.origin_occupied && !record.destination_reserved && !record.transport_claimed);
}

#[test]
fn arrival_at_inclusive_expiry_goes_to_fallback_and_releases_claims() {
    let mut book = TransferBook::default();
    begin_transit(&mut book, "op-1", Some("fallback"), 10);
    apply(
        &mut book,
        "op-1",
        "arrive-6",
        6,
        10,
        TransferEvent::Arrive {
            fallback_service_id: None,
        },
    );
    let record = book.record("op-1").unwrap();
    assert_eq!(record.state, TransferState::Expired);
    assert_eq!(record.location, TransferLocation::Fallback);
    assert_eq!(record.accountable_service_id, "fallback");
    assert!(!record.origin_occupied && !record.destination_reserved);
    assert!(!record.destination_occupied && !record.transport_claimed);
}

#[test]
fn missing_fallback_expiry_is_atomic_and_can_be_resolved_with_an_explicit_fallback() {
    let mut book = TransferBook::default();
    begin_transit(&mut book, "op-1", None, 10);
    let before = book.record("op-1").unwrap().clone();
    let missing = envelope(
        "op-1",
        "arrive-6",
        6,
        10,
        TransferEvent::Arrive {
            fallback_service_id: None,
        },
    );
    assert_eq!(book.apply(missing), Err(TransferError::MissingFallback));
    assert_eq!(book.record("op-1").unwrap(), &before);

    apply(
        &mut book,
        "op-1",
        "expire-6",
        6,
        10,
        TransferEvent::Expire {
            fallback_service_id: Some("fallback-2".into()),
        },
    );
    let expired = book.record("op-1").unwrap();
    assert_eq!(expired.state, TransferState::Expired);
    assert_eq!(expired.accountable_service_id, "fallback-2");
    assert!(
        !expired.origin_occupied && !expired.destination_reserved && !expired.transport_claimed
    );
}

#[test]
fn postdeparture_rejection_requires_and_records_fallback() {
    let mut book = TransferBook::default();
    begin_transit(&mut book, "op-1", None, 20);
    let before = book.record("op-1").unwrap().clone();
    assert_eq!(
        book.apply(envelope(
            "op-1",
            "reject-6",
            6,
            5,
            TransferEvent::Reject {
                fallback_service_id: None
            }
        )),
        Err(TransferError::MissingFallback)
    );
    assert_eq!(book.record("op-1").unwrap(), &before);
    apply(
        &mut book,
        "op-1",
        "reject-6b",
        6,
        5,
        TransferEvent::Reject {
            fallback_service_id: Some("fallback-2".into()),
        },
    );
    let rejected = book.record("op-1").unwrap();
    assert_eq!(rejected.state, TransferState::Rejected);
    assert_eq!(rejected.location, TransferLocation::Fallback);
    assert_eq!(rejected.accountable_service_id, "fallback-2");
    assert!(
        !rejected.origin_occupied && !rejected.destination_reserved && !rejected.transport_claimed
    );
}

#[test]
fn checkpoint_restore_preserves_state_cursors_and_duplicate_receipts() {
    let mut book = TransferBook::default();
    begin_transit(&mut book, "op-1", Some("fallback"), 20);
    let arrival = envelope(
        "op-1",
        "arrive-6",
        6,
        5,
        TransferEvent::Arrive {
            fallback_service_id: None,
        },
    );
    book.apply(arrival.clone()).unwrap();
    let bytes = book.to_json().unwrap();
    let mut restored = TransferBook::from_json(&bytes).unwrap();
    assert_eq!(restored, book);
    assert_eq!(
        restored.apply(arrival).unwrap(),
        ApplyOutcome::Duplicate(TransferState::Arrived)
    );
    apply(
        &mut restored,
        "op-1",
        "handover-7",
        7,
        6,
        TransferEvent::Handover,
    );
    assert_eq!(
        restored.record("op-1").unwrap().state,
        TransferState::HandoverComplete
    );
}

#[test]
fn incompatible_or_corrupt_snapshots_and_unknown_envelopes_fail_closed() {
    let mut book = TransferBook::default();
    book.apply(request("op-1", Some("fallback"))).unwrap();
    let mut snapshot = book.snapshot();
    snapshot.schema_version = 2;
    assert_eq!(
        TransferBook::restore(snapshot),
        Err(TransferError::UnsupportedSnapshotVersion(2))
    );

    let mut bad_envelope = envelope(
        "op-2",
        "request-1",
        1,
        0,
        TransferEvent::Request {
            person_id: "person-2".into(),
            episode_id: "episode-2".into(),
            origin_id: "o".into(),
            destination_id: "d".into(),
            fallback_service_id: Some("f".into()),
        },
    );
    bad_envelope.schema_version = 2;
    assert_eq!(
        book.apply(bad_envelope),
        Err(TransferError::UnsupportedEnvelopeVersion(2))
    );
    assert!(book.record("op-2").is_none());

    let mut value: serde_json::Value = serde_json::from_slice(&book.to_json().unwrap()).unwrap();
    value["records"]["op-1"]["origin_occupied"] = serde_json::Value::Bool(false);
    let corrupt = serde_json::to_vec(&value).unwrap();
    assert!(matches!(
        TransferBook::from_json(&corrupt),
        Err(TransferError::InvalidSnapshot(_))
    ));
}
