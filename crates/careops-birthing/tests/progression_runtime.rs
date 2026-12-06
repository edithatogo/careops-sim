use std::collections::HashMap;

use careops_birthing::trajectory::{PatientState, ServiceState};
use careops_birthing::{
    draw_hazard_threshold, evaluate_observation, resolve_competing_window, run_bounded_trajectory,
    CompetingCandidate, EpisodeState, EventKind, HazardClock, ProgressionError,
    TrajectoryStopReason,
};
use careops_core::pathway::{HazardRate, PathwayRngStreams, ScheduledEvent};
use serde::Deserialize;

const CASES: &str = include_str!("../../../tests/fixtures/birthing_progression_cases.json");

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<FixtureCase>,
}

#[derive(Deserialize)]
struct FixtureCase {
    case_id: String,
    service_state: String,
    events: Vec<FixtureEvent>,
    horizon_tick: u64,
    expected_winner: Option<u64>,
    expected_stale_siblings: Vec<u64>,
    expected_patient_effect: String,
    expected_service_state: String,
    expected_censored: bool,
}

#[derive(Deserialize)]
struct FixtureEvent {
    event_id: u64,
    tick: u64,
    priority: Option<u8>,
    kind: String,
    draw_owner: String,
}

fn kind(value: &str) -> EventKind {
    match value {
        "progression" => EventKind::Progression,
        "intervention" => EventKind::Intervention,
        "deterioration" => EventKind::Deterioration,
        other => panic!("unknown fixture event kind {other}"),
    }
}

fn service_state(value: &str) -> ServiceState {
    match value {
        "waiting" => ServiceState::Waiting,
        "transit" => ServiceState::Transit,
        other => panic!("unknown fixture service state {other}"),
    }
}

fn candidates(case: &FixtureCase, patient_id: u64) -> Vec<CompetingCandidate> {
    case.events
        .iter()
        .map(|event| CompetingCandidate {
            scheduled: ScheduledEvent {
                event_id: event.event_id,
                tick: event.tick,
                priority: event.priority.unwrap_or(u8::MAX),
                patient_id,
                generation: 0,
                description: format!("{}-{}", case.case_id, event.event_id),
            },
            kind: kind(&event.kind),
        })
        .collect()
}

fn patient_effect(episode: &EpisodeState) -> &'static str {
    match episode.patient.last_event {
        Some(EventKind::Progression) => "progression_event_recorded",
        Some(EventKind::Intervention) => "intervention_event_recorded",
        Some(EventKind::Deterioration) => "deterioration_event_recorded",
        None => "no_event_observed_before_horizon",
    }
}

#[test]
fn all_b11_cases_execute_with_competing_events_and_independent_service_state() {
    let fixture: Fixture = serde_json::from_str(CASES).expect("B1.1 fixture parses");
    assert_eq!(fixture.cases.len(), 8);
    for (index, case) in fixture.cases.iter().enumerate() {
        let initial_service = service_state(&case.service_state);
        let outcome = resolve_competing_window(
            EpisodeState {
                patient: PatientState::new(index as u64 + 1),
                service: initial_service,
                now_tick: 0,
                service_deadline_tick: Some(case.horizon_tick + 2),
            },
            candidates(case, index as u64 + 1),
            case.horizon_tick,
        )
        .expect("case has valid candidates");
        assert_eq!(
            outcome
                .winner
                .as_ref()
                .map(|event| event.scheduled.event_id),
            case.expected_winner,
            "{}",
            case.case_id
        );
        assert_eq!(
            outcome.stale_event_ids, case.expected_stale_siblings,
            "{}",
            case.case_id
        );
        assert_eq!(outcome.censored, case.expected_censored, "{}", case.case_id);
        assert_eq!(
            outcome.episode.service,
            service_state(&case.expected_service_state),
            "{}",
            case.case_id
        );
        assert_eq!(
            outcome.episode.service_deadline_tick,
            Some(case.horizon_tick + 2),
            "{}",
            case.case_id
        );
        for event in &case.events {
            let expected_owner = match event.kind.as_str() {
                "progression" | "deterioration" => "progression",
                "intervention" => "service",
                other => panic!("unknown event kind {other}"),
            };
            assert_eq!(
                event.draw_owner, expected_owner,
                "{} event {}",
                case.case_id, event.event_id
            );
        }
        assert_eq!(
            patient_effect(&outcome.episode),
            case.expected_patient_effect,
            "{}",
            case.case_id
        );
    }
}

#[test]
fn fixture_event_insertion_order_does_not_change_winner_or_stale_set() {
    let fixture: Fixture = serde_json::from_str(CASES).unwrap();
    for (index, case) in fixture.cases.iter().enumerate() {
        let patient_id = index as u64 + 1;
        let original = resolve_competing_window(
            EpisodeState {
                patient: PatientState::new(patient_id),
                service: service_state(&case.service_state),
                now_tick: 0,
                service_deadline_tick: Some(case.horizon_tick + 2),
            },
            candidates(case, patient_id),
            case.horizon_tick,
        )
        .unwrap();
        let mut reversed = candidates(case, patient_id);
        reversed.reverse();
        let reordered = resolve_competing_window(
            EpisodeState {
                patient: PatientState::new(patient_id),
                service: service_state(&case.service_state),
                now_tick: 0,
                service_deadline_tick: Some(case.horizon_tick + 2),
            },
            reversed,
            case.horizon_tick,
        )
        .unwrap();
        assert_eq!(original.winner, reordered.winner, "{}", case.case_id);
        assert_eq!(
            original.stale_event_ids, reordered.stale_event_ids,
            "{}",
            case.case_id
        );
    }
}

#[test]
fn stale_generation_is_rejected_and_horizon_is_censoring_not_completion() {
    let stale = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 501,
            tick: 1,
            priority: 1,
            patient_id: 5,
            generation: 0,
            description: "already-stale".into(),
        },
        kind: EventKind::Deterioration,
    };
    let mut patient = PatientState::new(5);
    patient.generation = 1;
    let outcome = resolve_competing_window(
        EpisodeState {
            patient,
            service: ServiceState::Transit,
            now_tick: 0,
            service_deadline_tick: Some(5),
        },
        vec![stale],
        4,
    )
    .unwrap();
    assert!(outcome.winner.is_none());
    assert_eq!(outcome.stale_event_ids, vec![501]);
    assert!(outcome.censored);
    assert_eq!(outcome.episode.patient.deterioration_events, 0);
    assert_eq!(outcome.episode.service, ServiceState::Transit);
    assert_eq!(outcome.episode.service_deadline_tick, Some(5));
}

#[test]
fn event_at_horizon_is_delivered_before_censoring() {
    let candidate = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 610,
            tick: 4,
            priority: 1,
            patient_id: 10,
            generation: 0,
            description: "at-horizon".into(),
        },
        kind: EventKind::Progression,
    };
    let outcome = resolve_competing_window(
        EpisodeState {
            patient: PatientState::new(10),
            service: ServiceState::Waiting,
            now_tick: 0,
            service_deadline_tick: Some(8),
        },
        vec![candidate],
        4,
    )
    .unwrap();
    assert_eq!(outcome.now_tick, 4);
    assert!(outcome.winner.is_some());
    assert!(!outcome.censored);
}

#[test]
fn event_before_current_time_is_rejected() {
    let candidate = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 612,
            tick: 3,
            priority: 1,
            patient_id: 10,
            generation: 0,
            description: "past-event".into(),
        },
        kind: EventKind::Progression,
    };
    let result = resolve_competing_window(
        EpisodeState {
            patient: PatientState::new(10),
            service: ServiceState::Waiting,
            now_tick: 4,
            service_deadline_tick: Some(8),
        },
        vec![candidate],
        9,
    );
    assert_eq!(result.unwrap_err(), ProgressionError::TimeWentBackwards);
}

#[test]
fn future_generation_candidate_is_rejected() {
    let future = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 611,
            tick: 1,
            priority: 1,
            patient_id: 10,
            generation: 1,
            description: "future-generation".into(),
        },
        kind: EventKind::Progression,
    };
    let result = resolve_competing_window(
        EpisodeState {
            patient: PatientState::new(10),
            service: ServiceState::Waiting,
            now_tick: 0,
            service_deadline_tick: None,
        },
        vec![future],
        4,
    );
    assert_eq!(result.unwrap_err(), ProgressionError::FutureGeneration);
}

fn scheduled_candidate(
    event_id: u64,
    tick: u64,
    generation: u32,
    kind: EventKind,
) -> CompetingCandidate {
    CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id,
            tick,
            priority: 1,
            patient_id: 99,
            generation,
            description: format!("trajectory-event-{event_id}"),
        },
        kind,
    }
}

#[test]
fn bounded_trajectory_advances_two_events_and_preserves_service_deadline() {
    let initial = EpisodeState {
        patient: PatientState::new(99),
        service: ServiceState::Waiting,
        now_tick: 0,
        service_deadline_tick: Some(20),
    };
    let first = vec![
        scheduled_candidate(701, 2, 0, EventKind::Progression),
        scheduled_candidate(702, 4, 0, EventKind::Intervention),
        scheduled_candidate(703, 6, 0, EventKind::Deterioration),
    ];
    let second = vec![
        scheduled_candidate(711, 5, 1, EventKind::Deterioration),
        scheduled_candidate(712, 8, 1, EventKind::Progression),
    ];
    let result = run_bounded_trajectory(initial, vec![first, second], 10, 2).unwrap();
    assert_eq!(
        result.stop_reason,
        TrajectoryStopReason::WindowBudgetExhausted
    );
    assert_eq!(result.windows.len(), 2);
    assert_eq!(result.windows[0].now_tick, 2);
    assert_eq!(result.windows[1].now_tick, 5);
    assert_eq!(result.final_episode.now_tick, 5);
    assert_eq!(result.final_episode.patient.generation, 2);
    assert_eq!(result.final_episode.patient.progression_events, 1);
    assert_eq!(result.final_episode.patient.deterioration_events, 1);
    assert_eq!(result.final_episode.service, ServiceState::Waiting);
    assert_eq!(result.final_episode.service_deadline_tick, Some(20));
}

#[test]
fn bounded_trajectory_censors_at_horizon_and_stops_later_windows() {
    let initial = EpisodeState {
        patient: PatientState::new(99),
        service: ServiceState::Transit,
        now_tick: 0,
        service_deadline_tick: Some(30),
    };
    let first = vec![scheduled_candidate(721, 2, 0, EventKind::Progression)];
    let beyond_horizon = vec![scheduled_candidate(731, 12, 1, EventKind::Deterioration)];
    let after_censor = vec![scheduled_candidate(741, 15, 1, EventKind::Intervention)];
    let result =
        run_bounded_trajectory(initial, vec![first, beyond_horizon, after_censor], 10, 5).unwrap();
    assert_eq!(result.stop_reason, TrajectoryStopReason::HorizonCensored);
    assert_eq!(result.windows.len(), 2);
    assert_eq!(result.final_episode.now_tick, 10);
    assert_eq!(result.final_episode.patient.progression_events, 1);
    assert_eq!(result.final_episode.patient.deterioration_events, 0);
    assert_eq!(result.final_episode.service, ServiceState::Transit);
    assert_eq!(result.final_episode.service_deadline_tick, Some(30));
}

#[test]
fn policy_projection_omits_deadlines_hazards_and_future_candidate_lists() {
    let mut episode = EpisodeState {
        patient: PatientState::new(99),
        service: ServiceState::Waiting,
        now_tick: 4,
        service_deadline_tick: Some(40),
    };
    episode.patient.deterioration_events = 1;
    episode.patient.last_event = Some(EventKind::Deterioration);
    let result = evaluate_observation(&episode, |observed| {
        if observed.service == ServiceState::Waiting && observed.deterioration_events > 0 {
            "synthetic-action-triggered"
        } else {
            "synthetic-noop"
        }
    });
    assert_eq!(result.decision, "synthetic-action-triggered");
    assert_eq!(result.observation.patient_id, 99);
    assert_eq!(result.observation.now_tick, 4);
    assert_eq!(result.observation.deterioration_events, 1);
    assert_eq!(result.observation.service, ServiceState::Waiting);

    let mut changed_future = episode.clone();
    changed_future.service_deadline_tick = Some(400);
    let repeated = evaluate_observation(&changed_future, |observed| {
        (observed.service, observed.deterioration_events)
    });
    assert_eq!(repeated.decision, (ServiceState::Waiting, 1));
    assert_eq!(
        result.observation,
        careops_birthing::observed_state(&episode)
    );
}

#[test]
fn bounded_trajectory_reports_input_exhaustion_without_claiming_completion() {
    let initial = EpisodeState {
        patient: PatientState::new(99),
        service: ServiceState::Transit,
        now_tick: 0,
        service_deadline_tick: None,
    };
    let only_window = vec![scheduled_candidate(741, 2, 0, EventKind::Intervention)];
    let result = run_bounded_trajectory(initial, vec![only_window], 10, 2).unwrap();
    assert_eq!(
        result.stop_reason,
        TrajectoryStopReason::InputWindowsExhausted
    );
    assert!(!result.windows[0].censored);
}

#[test]
fn bounded_trajectory_replay_is_identical() {
    let initial = EpisodeState {
        patient: PatientState::new(99),
        service: ServiceState::Waiting,
        now_tick: 0,
        service_deadline_tick: Some(9),
    };
    let windows = vec![vec![scheduled_candidate(751, 2, 0, EventKind::Progression)]];
    let first = run_bounded_trajectory(initial.clone(), windows.clone(), 8, 1).unwrap();
    let replay = run_bounded_trajectory(initial, windows, 8, 1).unwrap();
    assert_eq!(first, replay);
}

#[test]
fn old_generation_event_in_the_past_is_canceled_before_time_validation() {
    let stale = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 609,
            tick: 3,
            priority: 1,
            patient_id: 10,
            generation: 0,
            description: "stale-past-event".into(),
        },
        kind: EventKind::Deterioration,
    };
    let mut patient = PatientState::new(10);
    patient.generation = 1;
    let outcome = resolve_competing_window(
        EpisodeState {
            patient,
            service: ServiceState::Waiting,
            now_tick: 4,
            service_deadline_tick: Some(8),
        },
        vec![stale],
        9,
    )
    .unwrap();
    assert!(outcome.winner.is_none());
    assert_eq!(outcome.stale_event_ids, vec![609]);
    assert!(outcome.censored);
}

#[test]
fn duplicate_event_ids_are_rejected_before_dispatch() {
    let candidate = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 2,
            tick: 1,
            priority: 1,
            patient_id: 10,
            generation: 0,
            description: "dup".into(),
        },
        kind: EventKind::Progression,
    };
    let result = resolve_competing_window(
        EpisodeState {
            patient: PatientState::new(10),
            service: ServiceState::Waiting,
            now_tick: 0,
            service_deadline_tick: Some(10),
        },
        vec![candidate.clone(), candidate],
        5,
    );
    assert_eq!(result.unwrap_err(), ProgressionError::DuplicateEventId);
}

#[test]
fn candidates_for_another_patient_are_rejected() {
    let candidate = CompetingCandidate {
        scheduled: ScheduledEvent {
            event_id: 1,
            tick: 1,
            priority: 1,
            patient_id: 9,
            generation: 0,
            description: "wrong-patient".into(),
        },
        kind: EventKind::Progression,
    };
    let result = resolve_competing_window(
        EpisodeState {
            patient: PatientState::new(10),
            service: ServiceState::Waiting,
            now_tick: 0,
            service_deadline_tick: Some(10),
        },
        vec![candidate],
        5,
    );
    assert_eq!(result.unwrap_err(), ProgressionError::WrongPatient);
}

#[test]
fn residual_hazard_update_keeps_service_draws_and_deadline_independent() {
    let progression = PathwayRngStreams::new(77);
    let mut service_noise = PathwayRngStreams::new(77);
    let baseline_service_draw = service_noise.service_stream.next_exponential(0.25);
    let mut hazard = HazardRate::new("progression", 2.0);
    hazard
        .covariate_coefficients
        .insert("factor".into(), std::f64::consts::LN_2);
    let mut covariates = HashMap::from([("factor".into(), 0.0)]);
    let mut clock = HazardClock::new(
        "progression",
        EventKind::Progression,
        1,
        1,
        0,
        6.0,
        2.0,
        0,
        10,
    )
    .unwrap();
    assert_eq!(clock.next_event_tick(), Some(3));
    covariates.insert("factor".into(), 1.0);
    clock.update_covariates(1, &hazard, &covariates).unwrap();
    assert_eq!(clock.residual_threshold_at(1).unwrap(), 4.0);
    assert_eq!(clock.next_event_tick(), Some(2));
    assert_eq!(service_noise.service_stream.draw_count, 1);
    let independent_service_draw = PathwayRngStreams::new(77)
        .service_stream
        .next_exponential(0.25);
    assert_eq!(baseline_service_draw, independent_service_draw);
    assert_eq!(progression.progression_stream.draw_count, 0);
}

#[test]
fn event_kinds_draw_only_from_their_named_stream() {
    let mut baseline = PathwayRngStreams::new(1234);
    let mut with_intervention = PathwayRngStreams::new(1234);
    let intervention_threshold =
        draw_hazard_threshold(EventKind::Intervention, &mut with_intervention);
    assert!(intervention_threshold.is_finite() && intervention_threshold >= 0.0);
    let a = draw_hazard_threshold(EventKind::Progression, &mut baseline);
    let b = draw_hazard_threshold(EventKind::Progression, &mut with_intervention);
    assert_eq!(a, b);
}

#[test]
fn zero_hazard_censors_until_a_caller_supplies_a_positive_rate() {
    let clock = HazardClock::new(
        "quiescent",
        EventKind::Deterioration,
        1,
        1,
        0,
        1.0,
        0.0,
        0,
        1,
    )
    .unwrap();
    assert_eq!(clock.next_event_tick(), None);
    assert!(clock.candidate().is_none());
}
