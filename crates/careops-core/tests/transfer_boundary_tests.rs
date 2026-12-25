use careops_core::boundary::{simulate_ward_community_boundary, BoundaryError, BoundaryScenario};
use careops_core::registry::transfer::{TransferLocation, TransferState};

fn scenario(
    operation_id: &str,
    ready: u64,
    destination_available: Option<u64>,
    transport_delay: u64,
    horizon: u64,
) -> BoundaryScenario {
    BoundaryScenario {
        operation_id: operation_id.into(),
        person_id: format!("person-{operation_id}"),
        episode_id: format!("episode-{operation_id}"),
        origin_id: "ed".into(),
        destination_id: "destination-service".into(),
        fallback_service_id: Some("safe-fallback".into()),
        clinically_ready_tick: ready,
        destination_available_tick: destination_available,
        transport_delay_ticks: transport_delay,
        horizon_tick: horizon,
    }
}

#[test]
fn later_ward_availability_separates_readiness_departure_transport_and_handover() {
    let outcome = simulate_ward_community_boundary(&scenario("ward", 5, Some(9), 3, 30)).unwrap();
    assert_eq!(outcome.clinically_ready_tick, 5);
    assert_eq!(outcome.destination_available_tick, Some(9));
    assert_eq!(outcome.actual_departure_tick, Some(9));
    assert_eq!(outcome.actual_arrival_tick, Some(12));
    assert_eq!(outcome.handover_tick, Some(12));
    assert_eq!(
        outcome.transfer_state_at_horizon,
        TransferState::HandoverComplete
    );
    assert_eq!(outcome.location_at_horizon, TransferLocation::Destination);
    assert_eq!(
        outcome.accountable_service_at_horizon,
        "destination-service"
    );
    assert_eq!(outcome.boarding_ticks_to_departure_or_horizon, 4);
    assert_eq!(outcome.origin_occupancy_ticks_to_handover_or_horizon, 7);
    assert!(!outcome.origin_occupied_at_horizon);
    assert!(!outcome.destination_reserved_at_horizon);
    assert!(outcome.destination_occupied_at_horizon);
}

#[test]
fn community_place_unavailable_by_horizon_keeps_patient_boarding_at_origin() {
    let outcome =
        simulate_ward_community_boundary(&scenario("community", 4, Some(20), 5, 15)).unwrap();
    assert_eq!(outcome.actual_departure_tick, None);
    assert_eq!(outcome.actual_arrival_tick, None);
    assert_eq!(outcome.handover_tick, None);
    assert_eq!(outcome.transfer_state_at_horizon, TransferState::Offered);
    assert_eq!(outcome.location_at_horizon, TransferLocation::Origin);
    assert_eq!(outcome.accountable_service_at_horizon, "ed");
    assert_eq!(outcome.boarding_ticks_to_departure_or_horizon, 11);
    assert_eq!(outcome.origin_occupancy_ticks_to_handover_or_horizon, 11);
    assert!(outcome.origin_occupied_at_horizon);
    assert!(!outcome.destination_reserved_at_horizon);
    assert!(!outcome.destination_occupied_at_horizon);
}

#[test]
fn transport_beyond_horizon_retains_origin_occupancy_after_actual_departure() {
    let outcome = simulate_ward_community_boundary(&scenario("travel", 5, Some(5), 10, 9)).unwrap();
    assert_eq!(outcome.actual_departure_tick, Some(5));
    assert_eq!(outcome.actual_arrival_tick, None);
    assert_eq!(outcome.handover_tick, None);
    assert_eq!(outcome.transfer_state_at_horizon, TransferState::InTransit);
    assert_eq!(outcome.location_at_horizon, TransferLocation::Transport);
    assert_eq!(outcome.accountable_service_at_horizon, "ed");
    assert_eq!(outcome.boarding_ticks_to_departure_or_horizon, 0);
    assert_eq!(outcome.origin_occupancy_ticks_to_handover_or_horizon, 4);
    assert!(outcome.origin_occupied_at_horizon);
    assert!(outcome.destination_reserved_at_horizon);
    assert!(!outcome.destination_occupied_at_horizon);
}

#[test]
fn availability_before_readiness_does_not_reserve_or_depart_early() {
    let outcome =
        simulate_ward_community_boundary(&scenario("early-place", 5, Some(2), 2, 12)).unwrap();
    assert_eq!(outcome.actual_departure_tick, Some(5));
    assert_eq!(outcome.actual_arrival_tick, Some(7));
    assert_eq!(outcome.boarding_ticks_to_departure_or_horizon, 0);
}

#[test]
fn invalid_delay_horizon_and_tick_overflow_fail_closed() {
    assert_eq!(
        simulate_ward_community_boundary(&scenario("zero", 1, Some(1), 0, 10)),
        Err(BoundaryError::ZeroTransportDelay)
    );
    assert_eq!(
        simulate_ward_community_boundary(&scenario("early-horizon", 11, None, 1, 10)),
        Err(BoundaryError::HorizonBeforeReadiness)
    );
    assert_eq!(
        simulate_ward_community_boundary(&scenario(
            "overflow",
            u64::MAX - 2,
            Some(u64::MAX - 2),
            2,
            u64::MAX
        )),
        Err(BoundaryError::TickOverflow)
    );
}
