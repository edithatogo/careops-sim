//! Synthetic ED adapter compatibility with stable Core person/episode IDs.

use careops_core::identity::{
    ed_admission_event_id, ed_person_spawn_event_id, episode_id_for_entry, person_id_for_spawn,
    BirthEventId, EpisodeEventId, EpisodeStatus, IdentityCommand, IdentityLedger, LifecycleEventId,
    PersonOrigin, PersonStatus, RelationshipEventId, RelationshipKind, SpawnEventId,
};
use careops_core::transfer::ServiceId;
use careops_ed::identity::{EdAdmissionInput, EdIdentityAdapter};
use careops_ed::{parse_scenario_json, run_scenario};
use std::collections::BTreeSet;

#[test]
fn synthetic_ed_patient_ids_map_to_distinct_core_person_and_episode_ids() {
    let scenario = parse_scenario_json(include_str!("../examples/nominal_mvp.json")).unwrap();
    let baseline = run_scenario(&scenario).unwrap();
    let inputs: Vec<_> = scenario
        .patients
        .iter()
        .map(|patient| EdAdmissionInput {
            source_person_key: patient.patient_id.clone(),
            admission_key: format!("admission/{}", patient.patient_id),
            service_id: ServiceId::new(1),
        })
        .collect();
    let mut adapter = EdIdentityAdapter::new(42);
    let identities = adapter.admit_batch(0, &inputs).unwrap();

    // The adapter is a sidecar: the ED runner retains the original source IDs.
    assert_eq!(baseline.arrivals, 5);
    assert_eq!(baseline.completed, 5);
    assert_eq!(baseline.unfinished, 0);
    assert_eq!(baseline.patients.len(), scenario.patients.len());
    assert_eq!(
        scenario
            .patients
            .iter()
            .map(|p| &p.patient_id)
            .collect::<BTreeSet<_>>(),
        baseline
            .patients
            .iter()
            .map(|p| &p.patient_id)
            .collect::<BTreeSet<_>>()
    );
    assert_eq!(
        adapter.ledger().counts().people_created as usize,
        inputs.len()
    );
    assert_eq!(
        adapter.ledger().counts().service_entries as usize,
        inputs.len()
    );
    assert_eq!(
        identities
            .iter()
            .map(|id| id.person_id)
            .collect::<BTreeSet<_>>()
            .len(),
        inputs.len()
    );
    assert_eq!(
        identities
            .iter()
            .map(|id| id.episode_id)
            .collect::<BTreeSet<_>>()
            .len(),
        inputs.len()
    );
    for (input, identity) in inputs.iter().zip(&identities) {
        assert_eq!(
            identity.person_id,
            person_id_for_spawn(
                42,
                ed_person_spawn_event_id(42, &input.source_person_key).unwrap()
            )
            .unwrap()
        );
        assert_eq!(
            identity.episode_id,
            episode_id_for_entry(42, ed_admission_event_id(42, &input.admission_key).unwrap())
                .unwrap()
        );
        assert_eq!(
            adapter.ledger().person(identity.person_id).unwrap().status,
            PersonStatus::Living
        );
        assert_eq!(
            adapter.episode(identity.episode_id).unwrap().person_id,
            identity.person_id
        );
    }

    let mut ledger = adapter.ledger().clone();
    ledger
        .apply_tick(
            1,
            vec![IdentityCommand::ExitService {
                event_id: LifecycleEventId::new(1),
                episode_id: identities[0].episode_id,
            }],
        )
        .unwrap();
    assert_eq!(
        ledger.episode(identities[0].episode_id).unwrap().status,
        EpisodeStatus::Exited
    );
    assert_eq!(
        ledger.episode(identities[1].episode_id).unwrap().status,
        EpisodeStatus::Open
    );
    assert_eq!(
        ledger.person(identities[1].person_id).unwrap().status,
        PersonStatus::Living
    );
}

#[test]
fn clinical_consumer_keeps_parent_and_infant_episodes_independent_after_exit() {
    let namespace = 7;
    let parent_spawn = SpawnEventId::new(1);
    let infant_spawn = SpawnEventId::new(2);
    let parent_entry = EpisodeEventId::new(1);
    let infant_entry = EpisodeEventId::new(2);
    let parent = person_id_for_spawn(namespace, parent_spawn).unwrap();
    let infant = person_id_for_spawn(namespace, infant_spawn).unwrap();
    let parent_episode = episode_id_for_entry(namespace, parent_entry).unwrap();
    let infant_episode = episode_id_for_entry(namespace, infant_entry).unwrap();
    let mut ledger = IdentityLedger::new(namespace);
    ledger
        .apply_tick(
            0,
            vec![
                IdentityCommand::Spawn {
                    event_id: parent_spawn,
                    origin: PersonOrigin::ExternalEntry,
                },
                IdentityCommand::Spawn {
                    event_id: infant_spawn,
                    origin: PersonOrigin::Birth {
                        birth_event_id: BirthEventId::new(1),
                        infant_ordinal: 0,
                    },
                },
                IdentityCommand::EnterService {
                    event_id: parent_entry,
                    person_id: parent,
                    service_id: ServiceId::new(1),
                },
                IdentityCommand::EnterService {
                    event_id: infant_entry,
                    person_id: infant,
                    service_id: ServiceId::new(1),
                },
                IdentityCommand::AddRelationship {
                    event_id: RelationshipEventId::new(1),
                    kind: RelationshipKind::BirthParentOf,
                    from: parent,
                    to: infant,
                },
            ],
        )
        .unwrap();
    ledger
        .apply_tick(
            1,
            vec![IdentityCommand::ExitService {
                event_id: LifecycleEventId::new(1),
                episode_id: parent_episode,
            }],
        )
        .unwrap();
    let restored = IdentityLedger::restore(&ledger.checkpoint().unwrap()).unwrap();

    assert_eq!(
        restored.person(parent).unwrap().status,
        PersonStatus::Living
    );
    assert_eq!(
        restored.episode(parent_episode).unwrap().status,
        EpisodeStatus::Exited
    );
    assert_eq!(
        restored.person(infant).unwrap().status,
        PersonStatus::Living
    );
    assert_eq!(
        restored.episode(infant_episode).unwrap().status,
        EpisodeStatus::Open
    );
    assert_eq!(restored.counts().births, 1);
    assert_eq!(restored.relationships().len(), 1);
    assert_eq!(
        restored.relationships()[0].kind,
        RelationshipKind::BirthParentOf
    );
    assert_eq!(restored.relationships()[0].from, parent);
    assert_eq!(restored.relationships()[0].to, infant);
}
