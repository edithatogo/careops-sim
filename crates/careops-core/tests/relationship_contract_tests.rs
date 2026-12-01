//! Production CC-01 identity, lifecycle, and relationship contract tests.

use careops_core::identity::{
    AdmissionId, BirthRoute, EncounterId, IdentityError, PersonEpisodeRegistry, PersonId,
    PersonLifecycle, PersonSeed, ReferralId, RelationshipKind, ServiceEpisodeId,
    ServiceEpisodeKind, TransferId,
};
use careops_core::transfer::{
    ApplyOutcome, TRANSFER_ENVELOPE_VERSION, TransferBook, TransferEnvelope, TransferEvent,
    TransferState,
};
use kairo_ecs_types::EntityId;

fn person(value: &str) -> PersonId {
    PersonId::new(value).unwrap()
}

fn episode(value: &str) -> ServiceEpisodeId {
    ServiceEpisodeId::new(value).unwrap()
}

fn seed(value: &str) -> PersonSeed {
    PersonSeed::new(person(value), format!("person/{value}")).unwrap()
}

fn transfer_envelope(
    operation_id: &str,
    message_id: &str,
    sequence: u64,
    tick: u64,
    event: TransferEvent,
) -> TransferEnvelope {
    TransferEnvelope {
        schema_version: TRANSFER_ENVELOPE_VERSION,
        operation_id: operation_id.into(),
        message_id: message_id.into(),
        sequence,
        tick,
        event,
    }
}

fn apply_transfer(
    book: &mut TransferBook,
    operation_id: &str,
    message_id: &str,
    sequence: u64,
    tick: u64,
    event: TransferEvent,
) -> TransferState {
    match book
        .apply(transfer_envelope(
            operation_id,
            message_id,
            sequence,
            tick,
            event,
        ))
        .unwrap()
    {
        ApplyOutcome::Applied(state) | ApplyOutcome::Duplicate(state) => state,
    }
}

#[test]
fn stable_person_identity_is_distinct_from_recycled_ecs_handles() {
    let old_handle = EntityId::new(7, 1);
    let recycled_handle = EntityId::new(7, 2);
    assert_eq!(old_handle.index, recycled_handle.index);
    assert_ne!(old_handle, recycled_handle);

    let mut registry = PersonEpisodeRegistry::default();
    registry.enter_person(seed("person-a")).unwrap();
    registry.enter_person(seed("person-b")).unwrap();
    assert_eq!(registry.population_summary().created, 2);
    assert!(registry.person(&person("person-a")).is_some());
    assert!(registry.person(&person("person-b")).is_some());
}

#[test]
fn referral_encounter_admission_and_transfer_identifiers_are_separate_types() {
    let value = "record-1";
    let referral = ReferralId::new(value).unwrap();
    let encounter = EncounterId::new(value).unwrap();
    let admission = AdmissionId::new(value).unwrap();
    let transfer = TransferId::new(value).unwrap();
    assert_eq!(referral.as_str(), encounter.as_str());
    assert_eq!(admission.as_str(), transfer.as_str());
    // The wrappers deliberately do not convert between identifier domains.
}

#[test]
fn concurrent_episodes_and_readmission_keep_one_person_and_unique_episode_ids() {
    let mut registry = PersonEpisodeRegistry::default();
    let id = person("person-1");
    registry.enter_person(seed("person-1")).unwrap();
    registry
        .open_episode(
            episode("encounter-1"),
            id.clone(),
            ServiceEpisodeKind::Encounter,
        )
        .unwrap();
    registry
        .open_episode(
            episode("admission-1"),
            id.clone(),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();
    registry.close_episode(&episode("admission-1")).unwrap();
    registry
        .open_episode(
            episode("admission-2"),
            id.clone(),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();

    let episodes = registry.episodes_for(&id);
    assert_eq!(episodes.len(), 3);
    assert_eq!(episodes.iter().filter(|item| item.is_active()).count(), 2);
    assert_eq!(
        registry.open_episode(episode("admission-1"), id, ServiceEpisodeKind::Admission),
        Err(IdentityError::DuplicateEpisode(episode("admission-1")))
    );
    assert_eq!(registry.episodes_for(&person("person-1")).len(), 3);
}

#[test]
fn typed_relationships_are_one_to_many_and_reject_self_duplicate_and_cycles() {
    let mut registry = PersonEpisodeRegistry::default();
    for id in ["parent", "infant-a", "infant-b"] {
        registry.enter_person(seed(id)).unwrap();
    }
    let parent = person("parent");
    let infant_a = person("infant-a");
    let infant_b = person("infant-b");
    registry
        .add_relationship(parent.clone(), infant_a.clone(), RelationshipKind::ParentOf)
        .unwrap();
    registry
        .add_relationship(parent.clone(), infant_b.clone(), RelationshipKind::ParentOf)
        .unwrap();
    assert_eq!(registry.relationships().count(), 2);
    assert_eq!(
        registry.add_relationship(parent.clone(), parent.clone(), RelationshipKind::ParentOf),
        Err(IdentityError::SelfRelationship)
    );
    assert_eq!(
        registry.add_relationship(parent.clone(), infant_a.clone(), RelationshipKind::ParentOf),
        Err(IdentityError::DuplicateRelationship)
    );
    registry
        .add_relationship(
            infant_a.clone(),
            infant_b.clone(),
            RelationshipKind::DependentOf,
        )
        .unwrap();
    let before_cycle = registry.clone();
    assert_eq!(
        registry.add_relationship(infant_b, parent, RelationshipKind::DependentOf),
        Err(IdentityError::RelationshipCycle)
    );
    assert_eq!(registry, before_cycle, "cycle rejection changes no state");
}

#[test]
fn unlink_and_parent_exit_do_not_destroy_surviving_dependent_or_episode() {
    let mut registry = PersonEpisodeRegistry::default();
    let parent = person("parent");
    let infant = person("infant");
    registry.enter_person(seed("parent")).unwrap();
    registry.enter_person(seed("infant")).unwrap();
    registry
        .open_episode(
            episode("infant-episode"),
            infant.clone(),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();
    registry
        .add_relationship(parent.clone(), infant.clone(), RelationshipKind::ParentOf)
        .unwrap();

    registry.exit_person(&parent).unwrap();
    assert!(registry.unlink_relationship(&parent, &infant, RelationshipKind::ParentOf));
    assert_eq!(
        registry.person(&parent).unwrap().lifecycle(),
        PersonLifecycle::Exited
    );
    assert_eq!(
        registry.person(&infant).unwrap().lifecycle(),
        PersonLifecycle::Active
    );
    assert_eq!(registry.episodes_for(&infant).len(), 1);
    assert_eq!(registry.relationships().count(), 0);
}

#[test]
fn unlinking_birth_relationship_preserves_birth_history_and_survivor_across_restore() {
    let mut registry = PersonEpisodeRegistry::default();
    let parent = person("parent");
    let infant = person("infant");
    let infant_episode = episode("infant-admission");
    registry.enter_person(seed("parent")).unwrap();
    registry
        .record_birth(parent.clone(), BirthRoute::Operative, vec![seed("infant")])
        .unwrap();
    registry
        .open_episode(
            infant_episode.clone(),
            infant.clone(),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();

    assert!(registry.unlink_relationship(&parent, &infant, RelationshipKind::ParentOf));
    let restored = PersonEpisodeRegistry::from_json(&registry.to_json().unwrap()).unwrap();

    assert_eq!(restored.births().count(), 1);
    assert_eq!(restored.relationships().count(), 0);
    assert_eq!(
        restored.person(&infant).unwrap().lifecycle(),
        PersonLifecycle::Active
    );
    assert!(restored.episode(&infant_episode).unwrap().is_active());
    let summary = restored.population_summary();
    assert_eq!(summary.created, 2);
    assert_eq!(summary.born, 1);
    assert!(summary.is_conserved());
}

#[test]
fn vaginal_and_operative_multiple_births_create_distinct_linked_people() {
    for (route, prefix) in [(BirthRoute::Vaginal, "v"), (BirthRoute::Operative, "o")] {
        let mut registry = PersonEpisodeRegistry::default();
        registry
            .enter_person(seed(&format!("{prefix}-parent")))
            .unwrap();
        let parent = person(&format!("{prefix}-parent"));
        let infants = vec![
            seed(&format!("{prefix}-infant-1")),
            seed(&format!("{prefix}-infant-2")),
        ];
        registry
            .record_birth(parent.clone(), route, infants)
            .unwrap();
        assert_eq!(registry.births().last().unwrap().route(), route);
        assert_eq!(registry.births().last().unwrap().infants().len(), 2);
        for index in 1..=2 {
            let infant = person(&format!("{prefix}-infant-{index}"));
            assert_eq!(
                registry.person(&infant).unwrap().lifecycle(),
                PersonLifecycle::Active
            );
            assert!(
                registry
                    .relationships()
                    .any(|edge| edge.from() == &parent && edge.to() == &infant)
            );
        }
    }
}

#[test]
fn invalid_entry_birth_and_duplicate_spawn_leave_registry_unchanged() {
    let mut registry = PersonEpisodeRegistry::default();
    let before = registry.clone();
    assert_eq!(
        PersonId::new(" "),
        Err(IdentityError::InvalidIdentifier("person_id"))
    );
    assert_eq!(registry, before);
    assert_eq!(
        registry.record_birth(
            person("unknown-parent"),
            BirthRoute::Vaginal,
            vec![seed("infant")]
        ),
        Err(IdentityError::MissingPerson(person("unknown-parent")))
    );
    assert_eq!(registry, before);

    registry.enter_person(seed("parent")).unwrap();
    let before_bad_batch = registry.clone();
    assert_eq!(
        registry.record_birth(
            person("parent"),
            BirthRoute::Operative,
            vec![seed("new-infant"), seed("parent")]
        ),
        Err(IdentityError::ExistingPerson(person("parent")))
    );
    assert_eq!(
        registry, before_bad_batch,
        "invalid batch has no partial effects"
    );
    assert_eq!(
        registry.enter_person(seed("parent")),
        Err(IdentityError::DuplicatePerson(person("parent")))
    );
    assert_eq!(registry, before_bad_batch);
}

#[test]
fn entry_birth_exit_and_death_are_accounted_without_lifecycle_cascades() {
    let mut registry = PersonEpisodeRegistry::default();
    registry.enter_person(seed("parent")).unwrap();
    registry
        .record_birth(
            person("parent"),
            BirthRoute::Operative,
            vec![seed("infant")],
        )
        .unwrap();
    registry.exit_person(&person("parent")).unwrap();
    registry.mark_deceased(&person("infant")).unwrap();
    let summary = registry.population_summary();
    assert_eq!(summary.created, 2);
    assert_eq!(summary.entered, 1);
    assert_eq!(summary.born, 1);
    assert_eq!(summary.active, 0);
    assert_eq!(summary.exited, 1);
    assert_eq!(summary.deceased, 1);
    assert_eq!(
        summary.created,
        summary.active + summary.exited + summary.deceased
    );
}

#[test]
fn parent_and_infant_episodes_transfers_and_recovery_are_independent() {
    let parent = person("parent");
    let infant = person("infant");
    let parent_episode = episode("parent-admission");
    let infant_episode = episode("infant-admission");

    let mut identities = PersonEpisodeRegistry::default();
    identities.enter_person(seed("parent")).unwrap();
    identities
        .record_birth(parent.clone(), BirthRoute::Operative, vec![seed("infant")])
        .unwrap();
    identities
        .open_episode(
            parent_episode.clone(),
            parent.clone(),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();
    identities
        .open_episode(
            infant_episode.clone(),
            infant.clone(),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();

    let mut transfers = TransferBook::default();
    for (operation, person_id, episode_id) in [
        ("parent-transfer", "parent", "parent-admission"),
        ("infant-transfer", "infant", "infant-admission"),
    ] {
        apply_transfer(
            &mut transfers,
            operation,
            "request",
            1,
            0,
            TransferEvent::Request {
                person_id: person_id.into(),
                episode_id: episode_id.into(),
                origin_id: "origin".into(),
                destination_id: "destination".into(),
                fallback_service_id: Some("fallback".into()),
            },
        );
    }
    for (message, sequence, tick, event) in [
        ("offer", 2, 1, TransferEvent::Offer),
        ("reserve", 3, 2, TransferEvent::Reserve { expires_at: 20 }),
        ("begin-departure", 4, 3, TransferEvent::BeginDeparture),
        ("depart", 5, 4, TransferEvent::Depart),
        (
            "arrive",
            6,
            5,
            TransferEvent::Arrive {
                fallback_service_id: None,
            },
        ),
        ("handover", 7, 6, TransferEvent::Handover),
    ] {
        apply_transfer(
            &mut transfers,
            "parent-transfer",
            message,
            sequence,
            tick,
            event,
        );
    }
    assert_eq!(
        transfers.record("parent-transfer").unwrap().state,
        TransferState::HandoverComplete
    );
    assert_eq!(
        transfers.record("infant-transfer").unwrap().state,
        TransferState::Requested,
        "the infant transfer stays independent while the parent completes"
    );

    let mut identities = PersonEpisodeRegistry::from_json(&identities.to_json().unwrap()).unwrap();
    let mut transfers = TransferBook::from_json(&transfers.to_json().unwrap()).unwrap();
    identities.close_episode(&parent_episode).unwrap();
    identities.exit_person(&parent).unwrap();
    assert!(!identities.episode(&parent_episode).unwrap().is_active());
    assert_eq!(
        identities.person(&infant).unwrap().lifecycle(),
        PersonLifecycle::Active
    );
    assert!(identities.episode(&infant_episode).unwrap().is_active());

    for (message, sequence, tick, event) in [
        ("offer", 2, 7, TransferEvent::Offer),
        ("reserve", 3, 8, TransferEvent::Reserve { expires_at: 20 }),
        ("begin-departure", 4, 9, TransferEvent::BeginDeparture),
        ("depart", 5, 10, TransferEvent::Depart),
        (
            "arrive",
            6,
            11,
            TransferEvent::Arrive {
                fallback_service_id: None,
            },
        ),
        ("handover", 7, 12, TransferEvent::Handover),
    ] {
        apply_transfer(
            &mut transfers,
            "infant-transfer",
            message,
            sequence,
            tick,
            event,
        );
    }
    assert_eq!(
        transfers.record("infant-transfer").unwrap().state,
        TransferState::HandoverComplete
    );
    assert_eq!(
        identities.person(&parent).unwrap().lifecycle(),
        PersonLifecycle::Exited
    );
    assert!(identities.episode(&infant_episode).unwrap().is_active());
}

#[test]
fn stable_identity_stream_association_is_order_independent_and_survives_restore() {
    let mut first = PersonEpisodeRegistry::default();
    first.enter_person(seed("a")).unwrap();
    first.enter_person(seed("b")).unwrap();
    first
        .open_episode(
            episode("admission-a"),
            person("a"),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();
    first
        .open_episode(
            episode("encounter-b"),
            person("b"),
            ServiceEpisodeKind::Encounter,
        )
        .unwrap();
    first
        .add_relationship(person("a"), person("b"), RelationshipKind::DependentOf)
        .unwrap();

    let mut replay = PersonEpisodeRegistry::default();
    replay.enter_person(seed("b")).unwrap();
    replay.enter_person(seed("a")).unwrap();
    replay
        .open_episode(
            episode("encounter-b"),
            person("b"),
            ServiceEpisodeKind::Encounter,
        )
        .unwrap();
    replay
        .open_episode(
            episode("admission-a"),
            person("a"),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();
    replay
        .add_relationship(person("a"), person("b"), RelationshipKind::DependentOf)
        .unwrap();
    assert_eq!(
        first, replay,
        "stable IDs and streams ignore insertion order and ECS handles"
    );

    let restored = PersonEpisodeRegistry::from_json(&first.to_json().unwrap()).unwrap();
    assert_eq!(
        restored, first,
        "snapshot restore preserves registry and stream state"
    );
}

#[test]
fn restore_rejects_bad_version_and_referentially_invalid_snapshot() {
    let mut registry = PersonEpisodeRegistry::default();
    registry.enter_person(seed("person")).unwrap();
    let mut snapshot: serde_json::Value =
        serde_json::from_str(&registry.to_json().unwrap()).unwrap();
    snapshot["schema_version"] = serde_json::json!(u16::MAX);
    assert!(matches!(
        PersonEpisodeRegistry::from_json(&snapshot.to_string()),
        Err(IdentityError::UnsupportedSnapshotVersion(u16::MAX))
    ));

    let mut snapshot: serde_json::Value =
        serde_json::from_str(&registry.to_json().unwrap()).unwrap();
    snapshot["relationships"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "from": "missing-person",
            "to": "person",
            "kind": "parent_of"
        }));
    assert!(matches!(
        PersonEpisodeRegistry::from_json(&snapshot.to_string()),
        Err(IdentityError::InvalidSnapshot(_))
    ));
}

#[test]
fn restore_rejects_duplicate_ids_cycles_and_unbalanced_birth_accounting() {
    let mut registry = PersonEpisodeRegistry::default();
    registry.enter_person(seed("parent")).unwrap();
    registry.enter_person(seed("other")).unwrap();
    registry
        .open_episode(
            episode("parent-episode"),
            person("parent"),
            ServiceEpisodeKind::Admission,
        )
        .unwrap();
    registry
        .add_relationship(
            person("parent"),
            person("other"),
            RelationshipKind::ParentOf,
        )
        .unwrap();
    let original: serde_json::Value = serde_json::from_str(&registry.to_json().unwrap()).unwrap();

    let mut duplicate_person = original.clone();
    let duplicate = duplicate_person["people"][0].clone();
    duplicate_person["people"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(matches!(
        PersonEpisodeRegistry::from_json(&duplicate_person.to_string()),
        Err(IdentityError::InvalidSnapshot(_))
    ));

    let mut duplicate_episode = original.clone();
    let duplicate = duplicate_episode["episodes"][0].clone();
    duplicate_episode["episodes"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(matches!(
        PersonEpisodeRegistry::from_json(&duplicate_episode.to_string()),
        Err(IdentityError::InvalidSnapshot(_))
    ));

    let mut cycle = original.clone();
    cycle["relationships"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "from": "other",
            "to": "parent",
            "kind": "dependent_of"
        }));
    assert!(matches!(
        PersonEpisodeRegistry::from_json(&cycle.to_string()),
        Err(IdentityError::InvalidSnapshot(_))
    ));

    let mut unbalanced = PersonEpisodeRegistry::default();
    unbalanced.enter_person(seed("parent")).unwrap();
    unbalanced
        .record_birth(person("parent"), BirthRoute::Vaginal, vec![seed("infant")])
        .unwrap();
    let mut unbalanced: serde_json::Value =
        serde_json::from_str(&unbalanced.to_json().unwrap()).unwrap();
    unbalanced["births"] = serde_json::json!([]);
    assert!(matches!(
        PersonEpisodeRegistry::from_json(&unbalanced.to_string()),
        Err(IdentityError::InvalidSnapshot(_))
    ));
}
