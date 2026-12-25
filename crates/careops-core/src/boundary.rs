//! Minimal deterministic ward/community boundary fixture over the transfer book.
//!
//! Clinical readiness is an explicit input. This fixture models no clinical
//! policy, site eligibility or observed operational performance.

use crate::registry::transfer::{
    ApplyOutcome, TransferBook, TransferEnvelope, TransferError, TransferEvent, TransferLocation,
    TransferState, TRANSFER_ENVELOPE_VERSION,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryScenario {
    pub operation_id: String,
    pub person_id: String,
    pub episode_id: String,
    pub origin_id: String,
    pub destination_id: String,
    pub fallback_service_id: Option<String>,
    pub clinically_ready_tick: u64,
    pub destination_available_tick: Option<u64>,
    pub transport_delay_ticks: u64,
    pub horizon_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryOutcome {
    pub operation_id: String,
    pub clinically_ready_tick: u64,
    pub destination_available_tick: Option<u64>,
    pub actual_departure_tick: Option<u64>,
    pub actual_arrival_tick: Option<u64>,
    pub handover_tick: Option<u64>,
    pub transfer_state_at_horizon: TransferState,
    pub location_at_horizon: TransferLocation,
    pub accountable_service_at_horizon: String,
    pub origin_occupied_at_horizon: bool,
    pub destination_reserved_at_horizon: bool,
    pub destination_occupied_at_horizon: bool,
    pub boarding_ticks_to_departure_or_horizon: u64,
    pub origin_occupancy_ticks_to_handover_or_horizon: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundaryError {
    InvalidIdentifier(&'static str),
    HorizonBeforeReadiness,
    ZeroTransportDelay,
    TickOverflow,
    Transfer(TransferError),
}

/// Run one ED-origin transfer through a destination service boundary.
///
/// The destination is reserved only when both the patient is clinically ready
/// and a place is available. Origin occupancy and responsibility remain with
/// the origin through transit and release only when handover completes.
pub fn simulate_ward_community_boundary(
    scenario: &BoundaryScenario,
) -> Result<BoundaryOutcome, BoundaryError> {
    if scenario.horizon_tick < scenario.clinically_ready_tick {
        return Err(BoundaryError::HorizonBeforeReadiness);
    }
    if scenario.transport_delay_ticks == 0 {
        return Err(BoundaryError::ZeroTransportDelay);
    }
    for (value, name) in [
        (scenario.operation_id.as_str(), "operation_id"),
        (scenario.person_id.as_str(), "person_id"),
        (scenario.episode_id.as_str(), "episode_id"),
        (scenario.origin_id.as_str(), "origin_id"),
        (scenario.destination_id.as_str(), "destination_id"),
    ] {
        if value.trim().is_empty() {
            return Err(BoundaryError::InvalidIdentifier(name));
        }
    }

    let mut book = TransferBook::default();
    let mut sequence = 0;
    apply(
        &mut book,
        scenario,
        &mut sequence,
        scenario.clinically_ready_tick,
        TransferEvent::Request {
            person_id: scenario.person_id.clone(),
            episode_id: scenario.episode_id.clone(),
            origin_id: scenario.origin_id.clone(),
            destination_id: scenario.destination_id.clone(),
            fallback_service_id: scenario.fallback_service_id.clone(),
        },
    )?;
    apply(
        &mut book,
        scenario,
        &mut sequence,
        scenario.clinically_ready_tick,
        TransferEvent::Offer,
    )?;

    let departure_tick = scenario
        .destination_available_tick
        .filter(|available| *available <= scenario.horizon_tick)
        .map(|available| available.max(scenario.clinically_ready_tick));
    let mut actual_departure_tick = None;
    let mut actual_arrival_tick = None;
    let mut handover_tick = None;

    if let Some(departure) = departure_tick {
        let arrival = departure
            .checked_add(scenario.transport_delay_ticks)
            .ok_or(BoundaryError::TickOverflow)?;
        let expiry = arrival.checked_add(1).ok_or(BoundaryError::TickOverflow)?;
        apply(
            &mut book,
            scenario,
            &mut sequence,
            departure,
            TransferEvent::Reserve { expires_at: expiry },
        )?;
        apply(
            &mut book,
            scenario,
            &mut sequence,
            departure,
            TransferEvent::BeginDeparture,
        )?;
        apply(
            &mut book,
            scenario,
            &mut sequence,
            departure,
            TransferEvent::Depart,
        )?;
        actual_departure_tick = Some(departure);

        if arrival <= scenario.horizon_tick {
            apply(
                &mut book,
                scenario,
                &mut sequence,
                arrival,
                TransferEvent::Arrive {
                    fallback_service_id: None,
                },
            )?;
            apply(
                &mut book,
                scenario,
                &mut sequence,
                arrival,
                TransferEvent::Handover,
            )?;
            actual_arrival_tick = Some(arrival);
            handover_tick = Some(arrival);
        }
    }

    let record = book
        .record(&scenario.operation_id)
        .ok_or(BoundaryError::Transfer(TransferError::OperationNotFound(
            scenario.operation_id.clone(),
        )))?;
    let boarded_until = actual_departure_tick.unwrap_or(scenario.horizon_tick);
    let occupied_until = handover_tick.unwrap_or(scenario.horizon_tick);
    Ok(BoundaryOutcome {
        operation_id: scenario.operation_id.clone(),
        clinically_ready_tick: scenario.clinically_ready_tick,
        destination_available_tick: scenario.destination_available_tick,
        actual_departure_tick,
        actual_arrival_tick,
        handover_tick,
        transfer_state_at_horizon: record.state,
        location_at_horizon: record.location,
        accountable_service_at_horizon: record.accountable_service_id.clone(),
        origin_occupied_at_horizon: record.origin_occupied,
        destination_reserved_at_horizon: record.destination_reserved,
        destination_occupied_at_horizon: record.destination_occupied,
        boarding_ticks_to_departure_or_horizon: boarded_until
            .saturating_sub(scenario.clinically_ready_tick),
        origin_occupancy_ticks_to_handover_or_horizon: occupied_until
            .saturating_sub(scenario.clinically_ready_tick),
    })
}

fn apply(
    book: &mut TransferBook,
    scenario: &BoundaryScenario,
    sequence: &mut u64,
    tick: u64,
    event: TransferEvent,
) -> Result<(), BoundaryError> {
    *sequence += 1;
    let envelope = TransferEnvelope {
        schema_version: TRANSFER_ENVELOPE_VERSION,
        operation_id: scenario.operation_id.clone(),
        message_id: format!("{}-{}", scenario.operation_id, sequence),
        sequence: *sequence,
        tick,
        event,
    };
    match book.apply(envelope).map_err(BoundaryError::Transfer)? {
        ApplyOutcome::Applied(_) => Ok(()),
        ApplyOutcome::Duplicate(_) => unreachable!("boundary emits each logical message once"),
    }
}
