use careops_core::registry::identity::{
    BirthMessageId, BirthRoute, IdentityError, PersonEpisodeRegistry, PersonId, PersonSeed,
    ServiceEpisodeId, ServiceEpisodeKind,
};
use careops_core::registry::transfer::{
    ApplyOutcome, TransferBook, TransferEnvelope, TransferEvent, TransferState,
    TRANSFER_ENVELOPE_VERSION,
};

fn person(value: &str) -> PersonId {
    PersonId::new(value).unwrap()
}

fn seed(value: &str) -> PersonSeed {
    PersonSeed::new(person(value), format!("birth-test/{value}")).unwrap()
}

fn registry_with_parent() -> PersonEpisodeRegistry {
    let mut registry = PersonEpisodeRegistry::default();
    registry.enter_person(seed("parent")).unwrap();
    registry
}

fn transfer_request(operation_id: &str, person_id: &str, destination_id: &str) -> TransferEnvelope {
    TransferEnvelope {
        schema_version: TRANSFER_ENVELOPE_VERSION,
        operation_id: operation_id.to_owned(),
        message_id: format!("{operation_id}/request"),
        sequence: 1,
        tick: 1,
        event: TransferEvent::Request {
            person_id: person_id.to_owned(),
            episode_id: format!("{person_id}/episode"),
            origin_id: "origin".to_owned(),
            destination_id: destination_id.to_owned(),
            fallback_service_id: None,
        },
    }
}

fn transfer_event(operation_id: &str, sequence: u64, event: TransferEvent) -> TransferEnvelope {
    TransferEnvelope {
        schema_version: TRANSFER_ENVELOPE_VERSION,
        operation_id: operation_id.to_owned(),
        message_id: format!("{operation_id}/message-{sequence}"),
        sequence,
        tick: sequence,
        event,
    }
}

#[test]
fn duplicate_birth_message_is_rejected_after_restore_without_mutation() {
    let mut registry = registry_with_parent();
    registry
        .record_birth_message(
            BirthMessageId::new("message-1").unwrap(),
            person("parent"),
            BirthRoute::Vaginal,
            vec![seed("infant-1"), seed("infant-2")],
        )
        .unwrap();
    let mut restored = PersonEpisodeRegistry::from_json(&registry.to_json().unwrap()).unwrap();
    let before = restored.to_json().unwrap();

    let result = restored.record_birth_message(
        BirthMessageId::new("message-1").unwrap(),
        person("parent"),
        BirthRoute::Operative,
        vec![seed("replay-infant")],
    );

    assert!(matches!(
        result,
        Err(IdentityError::DuplicateBirthMessage(_))
    ));
    assert_eq!(restored.to_json().unwrap(), before);
    assert_eq!(restored.population_summary().born, 2);
}

#[test]
fn invalid_birth_message_does_not_reserve_its_id_or_partially_create_people() {
    let mut registry = registry_with_parent();
    let message = BirthMessageId::new("message-1").unwrap();

    assert_eq!(
        registry.record_birth_message(
            message.clone(),
            person("parent"),
            BirthRoute::Vaginal,
            vec![],
        ),
        Err(IdentityError::EmptyBirth)
    );
    assert_eq!(registry.population_summary().created, 1);

    registry
        .record_birth_message(
            message,
            person("parent"),
            BirthRoute::Vaginal,
            vec![seed("infant-1")],
        )
        .unwrap();
    assert_eq!(registry.population_summary().born, 1);
}

#[test]
fn version_one_identity_snapshot_remains_readable_and_upgrades_on_write() {
    let mut registry = registry_with_parent();
    registry
        .record_birth(
            person("parent"),
            BirthRoute::Operative,
            vec![seed("infant")],
        )
        .unwrap();
    let mut legacy: serde_json::Value = serde_json::from_str(&registry.to_json().unwrap()).unwrap();
    legacy["schema_version"] = serde_json::json!(1);
    for birth in legacy["births"].as_array_mut().unwrap() {
        birth.as_object_mut().unwrap().remove("message_id");
    }

    let restored = PersonEpisodeRegistry::from_json(&legacy.to_string()).unwrap();
    let upgraded: serde_json::Value = serde_json::from_str(&restored.to_json().unwrap()).unwrap();
    assert_eq!(upgraded["schema_version"], 2);
    assert_eq!(restored.births().count(), 1);
    assert_eq!(restored.births().next().unwrap().message_id(), None);
}

#[test]
fn restore_rejects_duplicate_birth_message_ids_in_snapshot_history() {
    let mut registry = registry_with_parent();
    for (message, infant) in [("message-1", "infant-1"), ("message-2", "infant-2")] {
        registry
            .record_birth_message(
                BirthMessageId::new(message).unwrap(),
                person("parent"),
                BirthRoute::Vaginal,
                vec![seed(infant)],
            )
            .unwrap();
    }
    let mut snapshot: serde_json::Value =
        serde_json::from_str(&registry.to_json().unwrap()).unwrap();
    snapshot["births"][1]["message_id"] = serde_json::json!("message-1");

    assert!(matches!(
        PersonEpisodeRegistry::from_json(&snapshot.to_string()),
        Err(IdentityError::InvalidSnapshot(_))
    ));
}

#[test]
fn multiple_birth_people_can_be_routed_to_distinct_service_destinations() {
    let mut registry = registry_with_parent();
    registry
        .record_birth_message(
            BirthMessageId::new("message-1").unwrap(),
            person("parent"),
            BirthRoute::Operative,
            vec![seed("infant-1"), seed("infant-2")],
        )
        .unwrap();
    let mut book = TransferBook::default();

    for (infant, destination) in [("infant-1", "service-a"), ("infant-2", "service-b")] {
        registry
            .open_episode(
                ServiceEpisodeId::new(format!("{infant}/episode")).unwrap(),
                person(infant),
                ServiceEpisodeKind::Admission,
            )
            .unwrap();
        assert_eq!(
            book.apply(transfer_request(
                &format!("{infant}/transfer"),
                infant,
                destination
            )),
            Ok(ApplyOutcome::Applied(TransferState::Requested))
        );
        let operation_id = format!("{infant}/transfer");
        for (sequence, event, expected) in [
            (2, TransferEvent::Offer, TransferState::Offered),
            (
                3,
                TransferEvent::Reserve { expires_at: 20 },
                TransferState::Reserved,
            ),
            (4, TransferEvent::BeginDeparture, TransferState::Departing),
            (5, TransferEvent::Depart, TransferState::InTransit),
            (
                6,
                TransferEvent::Arrive {
                    fallback_service_id: None,
                },
                TransferState::Arrived,
            ),
            (7, TransferEvent::Handover, TransferState::HandoverComplete),
        ] {
            assert_eq!(
                book.apply(transfer_event(&operation_id, sequence, event)),
                Ok(ApplyOutcome::Applied(expected))
            );
        }
    }

    assert_eq!(
        book.record("infant-1/transfer").unwrap().destination_id,
        "service-a"
    );
    assert_eq!(
        book.record("infant-2/transfer").unwrap().destination_id,
        "service-b"
    );
    assert!(
        book.record("infant-1/transfer")
            .unwrap()
            .destination_occupied
    );
    assert!(
        book.record("infant-2/transfer")
            .unwrap()
            .destination_occupied
    );
    assert_eq!(registry.population_summary().born, 2);
}
