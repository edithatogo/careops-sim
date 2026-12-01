use std::collections::BTreeMap;

use careops_core::transfer::{
    ApplyOutcome, ClaimDisposition, EpisodeId, MessageId, PersonId, ResourceId, ServiceId,
    TransferCommand, TransferEnvelope, TransferLocation, TransferManager, TransferOperationId,
    TransferRequest, TransferState,
};
use careops_core::ward_community::{simulate, WardCommunityScenario, WardCommunityState};
use careops_ed::disposition::boarding::{compute_endpoints, BedOffer};
use careops_ed::disposition::{
    run_with_disposition, DecisionPolicy, DecisionReveal, DispositionBinding, DispositionIntent,
};
use careops_ed::pathway::{PathwayConfig, PathwayPatient, ServiceProvenance, StageKind, StageWork};
use careops_ed::{parse_scenario_json, Provenance};

const WARD: ServiceId = ServiceId::new(1);
const COMMUNITY: ServiceId = ServiceId::new(2);
const WARD_BED: ResourceId = ResourceId::new(10);
const COMMUNITY_PLACE: ResourceId = ResourceId::new(20);

fn apply(
    book: &mut TransferManager,
    operation_id: TransferOperationId,
    sequence: u64,
    tick: u64,
    command: TransferCommand,
) {
    assert_eq!(
        book.apply(TransferEnvelope::new(
            operation_id,
            MessageId::new(operation_id.value() * 100 + sequence),
            sequence - 1,
            tick,
            command,
        )),
        Ok(ApplyOutcome::Applied)
    );
}

fn transfer_request(book: &mut TransferManager, operation_id: TransferOperationId, tick: u64) {
    apply(
        book,
        operation_id,
        1,
        tick,
        TransferCommand::Request {
            request: TransferRequest {
                person_id: PersonId::new(1),
                episode_id: EpisodeId::new(1),
                origin_service: WARD,
                destination_service: COMMUNITY,
                request_expires_at: None,
                origin_resources: vec![WARD_BED],
            },
        },
    );
}

fn ed_admission_pathway() -> (
    Vec<careops_ed::disposition::DispositionResult>,
    PathwayPatient,
) {
    let scenario = parse_scenario_json(include_str!("../examples/one_patient.json")).unwrap();
    let mut capacity_location = scenario.capacity_location;
    capacity_location.staff_roles[0].counts[0].reference = "synthetic.fixture".into();
    let resource_template = capacity_location.resource_buckets[0].clone();
    let task_template = capacity_location.task_classes[0].clone();
    let eligibility_template = capacity_location.eligibility[0].clone();
    let stages = [
        ("triage", StageKind::Triage),
        ("assessment", StageKind::Assessment),
        ("treatment", StageKind::Treatment),
    ]
    .into_iter()
    .map(|(name, kind)| {
        let resource_id = format!("resource.{name}");
        let task_class_id = format!("task.{name}");
        let mut resource = resource_template.clone();
        resource.resource_id.clone_from(&resource_id);
        capacity_location.resource_buckets.push(resource);
        let mut task = task_template.clone();
        task.task_class_id.clone_from(&task_class_id);
        task.name = format!("synthetic {name}");
        capacity_location.task_classes.push(task);
        let mut eligibility = eligibility_template.clone();
        eligibility.task_class_id.clone_from(&task_class_id);
        capacity_location.eligibility.push(eligibility);
        StageWork {
            kind,
            resource_id,
            task_class_id,
            duration_ticks: 1,
        }
    })
    .collect();
    let patient = PathwayPatient {
        patient_id: "synthetic-patient-1".into(),
        arrival_tick: 1,
        mode: "synthetic".into(),
        acuity: 3,
        stages,
    };
    let config = PathwayConfig {
        version: 1,
        horizon_ticks: 40,
        provenance: Provenance {
            class: "synthetic".into(),
            notes: "A6.2 deterministic ED-to-ward-to-community fixture".into(),
        },
        capacity_location,
        patients: vec![patient.clone()],
    };
    let policy = DecisionPolicy {
        version: 1,
        provenance: ServiceProvenance {
            class: "synthetic".into(),
            notes: "A6.2 synthetic disposition observation".into(),
        },
        reveal_at: DecisionReveal::TreatmentCompletion,
    };
    let decisions = [DispositionBinding {
        patient_id: patient.patient_id.clone(),
        latent_intent: DispositionIntent::Admission,
    }];
    (
        run_with_disposition(&config, &policy, &decisions).unwrap(),
        patient,
    )
}

fn boundary_scenario(
    destination_available_tick: Option<u64>,
    horizon_tick: u64,
) -> WardCommunityScenario {
    WardCommunityScenario {
        ward_patient_ready_tick: 12,
        ed_patient_ready_tick: 4,
        community_place_available_tick: destination_available_tick,
        transport_pickup_available_tick: Some(12),
        transport_duration_ticks: 2,
        handover_acceptance_delay_ticks: Some(0),
        horizon_tick,
    }
}

#[test]
fn deterministic_ed_ward_community_flow_preserves_transfer_and_censoring_contracts() {
    // ED work completes at tick 4. The offer is not available until tick 8,
    // so readiness and physical departure remain distinct.
    let (ed, patient) = ed_admission_pathway();
    assert_eq!(ed[0].decision.as_ref().unwrap().observed_tick, 4);
    let pathway_results = ed
        .iter()
        .map(|result| result.pathway.clone())
        .collect::<Vec<_>>();
    let mut intents = BTreeMap::new();
    intents.insert(patient.patient_id.clone(), DispositionIntent::Admission);
    let ward_offer = BedOffer {
        offer_id: "ward-offer-1".into(),
        patient_id: patient.patient_id.clone(),
        destination: "ward.synthetic".into(),
        available_tick: 8,
        withdrawn_tick: 20,
        transfer_duration_ticks: 2,
    };
    let ward =
        compute_endpoints(&pathway_results, &[patient], &intents, &[ward_offer], 40).unwrap();
    let ed_to_ward = &ward.patients[0];
    assert_eq!(ed_to_ward.boarding_interval.as_ref().unwrap().start_tick, 4);
    assert_eq!(ed_to_ward.boarding_interval.as_ref().unwrap().end_tick, 8);
    assert_eq!(ed_to_ward.transfer_interval.as_ref().unwrap().start_tick, 8);
    assert_eq!(ed_to_ward.transfer_interval.as_ref().unwrap().end_tick, 10);
    assert_eq!(
        ed_to_ward.realized_outcome.as_ref().unwrap().kind,
        "transferred"
    );
    assert_eq!(ward.counts.arrivals, 1);
    assert_eq!(ward.counts.terminal, 1);
    assert_eq!(ward.counts.unfinished, 0);

    // Once in the minimal ward, downstream community scarcity delays departure
    // from clinical readiness at tick 12 until the place is available at tick 18.
    let community = simulate(boundary_scenario(Some(18), 30)).unwrap();
    assert_eq!(community.state, WardCommunityState::HandoverComplete);
    assert_eq!(community.actual_ward_departure_tick, Some(18));
    assert_eq!(community.community_arrival_tick, Some(20));
    assert_eq!(community.handover_complete_tick, Some(20));
    assert_eq!(community.ward_occupancy_after_ready_ticks, 6);
    assert_eq!(community.origin_claim_hold_after_ready_ticks, 8);
    assert!(!community.ward_physically_occupied_at_horizon);
    assert!(!community.origin_claim_held_at_horizon);

    let mut completed_book = TransferManager::default();
    let completed_op = TransferOperationId::new(1);
    transfer_request(&mut completed_book, completed_op, 12);
    apply(
        &mut completed_book,
        completed_op,
        2,
        12,
        TransferCommand::Offer { expires_at: None },
    );
    apply(
        &mut completed_book,
        completed_op,
        3,
        18,
        TransferCommand::Reserve {
            resources: vec![COMMUNITY_PLACE],
            expires_at: None,
        },
    );
    apply(
        &mut completed_book,
        completed_op,
        4,
        18,
        TransferCommand::BeginDeparture,
    );
    apply(
        &mut completed_book,
        completed_op,
        5,
        18,
        TransferCommand::Depart,
    );
    apply(
        &mut completed_book,
        completed_op,
        6,
        20,
        TransferCommand::Arrive,
    );
    apply(
        &mut completed_book,
        completed_op,
        7,
        20,
        TransferCommand::CompleteHandover,
    );
    let completed = completed_book.snapshot(completed_op).unwrap();
    assert_eq!(completed.state, TransferState::HandoverComplete);
    assert_eq!(completed.location, TransferLocation::Service(COMMUNITY));
    assert_eq!(completed.owner_service, COMMUNITY);
    assert!(completed_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == COMMUNITY_PLACE
            && claim.disposition == ClaimDisposition::Occupied));
    assert!(!completed_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == WARD_BED));

    // A rejected offer while the request is still at the origin is terminal for
    // that operation, but the person remains there and no destination is booked.
    let mut rejected_book = TransferManager::default();
    let rejected_op = TransferOperationId::new(2);
    transfer_request(&mut rejected_book, rejected_op, 12);
    apply(
        &mut rejected_book,
        rejected_op,
        2,
        12,
        TransferCommand::Offer { expires_at: None },
    );
    apply(
        &mut rejected_book,
        rejected_op,
        3,
        13,
        TransferCommand::Reject,
    );
    let rejected = rejected_book.snapshot(rejected_op).unwrap();
    assert_eq!(rejected.state, TransferState::Rejected);
    assert_eq!(rejected.location, TransferLocation::Service(WARD));
    assert!(rejected_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == WARD_BED));
    assert!(!rejected_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == COMMUNITY_PLACE));

    // An accepted bed offer whose availability window closes before acceptance
    // cannot be consumed; ED boarding is right-censored at the run horizon.
    let (expired_ed, expired_patient) = ed_admission_pathway();
    let expired_pathways = expired_ed
        .iter()
        .map(|result| result.pathway.clone())
        .collect::<Vec<_>>();
    let mut expired_intents = BTreeMap::new();
    expired_intents.insert(
        expired_patient.patient_id.clone(),
        DispositionIntent::Admission,
    );
    let expired = compute_endpoints(
        &expired_pathways,
        std::slice::from_ref(&expired_patient),
        &expired_intents,
        &[BedOffer {
            offer_id: "expired-ward-offer".into(),
            patient_id: expired_patient.patient_id.clone(),
            destination: "ward.synthetic".into(),
            available_tick: 2,
            withdrawn_tick: 3,
            transfer_duration_ticks: 1,
        }],
        16,
    )
    .unwrap();
    assert_eq!(expired.counts.unfinished, 1);
    assert_eq!(expired.patients[0].endpoint_state, "unfinished_at_horizon");
    assert_eq!(
        expired.patients[0].unfinished_reason.as_deref(),
        Some("boarding_without_compatible_offer")
    );
    assert_eq!(
        expired.patients[0]
            .boarding_interval
            .as_ref()
            .unwrap()
            .end_tick,
        16
    );
    assert_eq!(expired.patients[0].realized_outcome, None);

    // Cancellation before departure releases the destination reservation while
    // preserving the origin location and occupancy.
    let mut cancelled_book = TransferManager::default();
    let cancelled_op = TransferOperationId::new(3);
    transfer_request(&mut cancelled_book, cancelled_op, 12);
    apply(
        &mut cancelled_book,
        cancelled_op,
        2,
        12,
        TransferCommand::Offer { expires_at: None },
    );
    apply(
        &mut cancelled_book,
        cancelled_op,
        3,
        13,
        TransferCommand::Reserve {
            resources: vec![COMMUNITY_PLACE],
            expires_at: Some(25),
        },
    );
    apply(
        &mut cancelled_book,
        cancelled_op,
        4,
        14,
        TransferCommand::Cancel,
    );
    let cancelled = cancelled_book.snapshot(cancelled_op).unwrap();
    assert_eq!(cancelled.state, TransferState::Cancelled);
    assert_eq!(cancelled.location, TransferLocation::Service(WARD));
    assert_eq!(cancelled.owner_service, WARD);
    assert!(cancelled_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == WARD_BED));
    assert!(!cancelled_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == COMMUNITY_PLACE));

    // If a community place is not available before the horizon, the person is
    // censored while still with the ward. If already departed, the origin stays
    // responsible and occupied through transit until handover.
    let waiting = simulate(boundary_scenario(None, 18)).unwrap();
    assert_eq!(waiting.actual_ward_departure_tick, None);
    assert_eq!(waiting.state, WardCommunityState::WaitingForCommunity);
    assert!(waiting.ward_physically_occupied_at_horizon);
    assert!(waiting.origin_claim_held_at_horizon);
    let mut waiting_book = TransferManager::default();
    let waiting_op = TransferOperationId::new(4);
    transfer_request(&mut waiting_book, waiting_op, 12);
    apply(
        &mut waiting_book,
        waiting_op,
        2,
        12,
        TransferCommand::Offer { expires_at: None },
    );
    let waiting_transfer = waiting_book.snapshot(waiting_op).unwrap();
    assert_eq!(waiting_transfer.state, TransferState::Offered);
    assert_eq!(waiting_transfer.location, TransferLocation::Service(WARD));
    assert!(waiting_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == WARD_BED));
    assert!(!waiting_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == COMMUNITY_PLACE));

    let in_transit = simulate(boundary_scenario(Some(18), 19)).unwrap();
    assert_eq!(in_transit.actual_ward_departure_tick, Some(18));
    assert_eq!(in_transit.community_arrival_tick, None);
    assert_eq!(in_transit.handover_complete_tick, None);
    assert_eq!(in_transit.state, WardCommunityState::InTransit);
    assert!(!in_transit.ward_physically_occupied_at_horizon);
    assert!(in_transit.origin_claim_held_at_horizon);
    let mut transit_book = TransferManager::default();
    let transit_op = TransferOperationId::new(5);
    transfer_request(&mut transit_book, transit_op, 12);
    apply(
        &mut transit_book,
        transit_op,
        2,
        12,
        TransferCommand::Offer { expires_at: None },
    );
    apply(
        &mut transit_book,
        transit_op,
        3,
        18,
        TransferCommand::Reserve {
            resources: vec![COMMUNITY_PLACE],
            expires_at: None,
        },
    );
    apply(
        &mut transit_book,
        transit_op,
        4,
        18,
        TransferCommand::BeginDeparture,
    );
    apply(
        &mut transit_book,
        transit_op,
        5,
        18,
        TransferCommand::Depart,
    );
    transit_book.advance_to(19).unwrap();
    let transit_transfer = transit_book.snapshot(transit_op).unwrap();
    assert_eq!(transit_transfer.state, TransferState::InTransit);
    assert_eq!(
        transit_transfer.location,
        TransferLocation::Transport {
            from: WARD,
            to: COMMUNITY
        }
    );
    assert_eq!(transit_transfer.owner_service, WARD);
    assert!(transit_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == WARD_BED && claim.disposition == ClaimDisposition::Held));
    assert!(transit_book
        .claims()
        .iter()
        .any(|claim| claim.resource_id == COMMUNITY_PLACE
            && claim.disposition == ClaimDisposition::InFlightHold));
}
