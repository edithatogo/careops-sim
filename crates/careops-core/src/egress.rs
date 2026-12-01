//! Decoupled egress sinks, handover contracts, and interfacility transport boundaries.
//!
//! Models unit disposition, patient transfers, and downstream boarding holds
//! without tightly coupling domain modules.

use serde::{Deserialize, Serialize};

/// Transport modality used for patient transit between facilities or care units.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportModality {
    /// Acute emergency road ambulance.
    RoadAmbulance,
    /// Non-acute patient transport service vehicle.
    PatientTransportVan,
    /// Rotary-wing rescue helicopter.
    RescueHelicopter,
    /// Fixed-wing aeromedical transport (e.g. RFDS).
    FixedWingAir,
    /// Commercial taxi or rideshare.
    CommercialTaxi,
    /// Family or self-transport via private vehicle.
    PrivateVehicle,
    /// Internal bed, trolley, or wheelchair transit within facility.
    InternalTransit,
    /// Custom modality.
    Custom(String),
}

/// Clinical crew capability accompanying a transit stream.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewStream {
    /// Basic patient transport / EMT.
    PatientTransportOfficer,
    /// Advanced Care Paramedic.
    AdvancedCareParamedic,
    /// Critical Care Paramedic.
    CriticalCareParamedic,
    /// Specialized Medical Retrieval Team (Doctor + Flight Nurse).
    MedicalRetrievalTeam,
    /// Unescorted / family accompanied.
    Unescorted,
    /// Custom crew stream.
    Custom(String),
}

/// Handover data payload transferred across care boundaries.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HandoverPayload {
    pub patient_id: String,
    pub source_unit: String,
    pub target_unit: String,
    pub departure_tick: u64,
    pub transit_ticks: u64,
    pub modality: TransportModality,
    pub crew: CrewStream,
    pub clinical_summary: String,
}

/// Outcome of attempting to admit a patient to an egress sink.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub enum EgressOutcome {
    /// Patient accepted into target unit; scheduled to arrive at `arrival_tick`.
    Accepted { arrival_tick: u64 },
    /// Target unit has zero capacity / backpressure; patient must board in source unit.
    BoardingHold { reason: String, retry_at_tick: u64 },
    /// Transfer permanently rejected (e.g. referral criteria unmet).
    Rejected { reason: String },
}

/// Egress sink trait defining acceptance, transit delay, and boarding backpressure.
pub trait EgressSink: std::fmt::Debug {
    /// Target unit or destination name.
    fn name(&self) -> &str;

    /// Attempt to admit a patient with handover payload at the given simulation tick.
    fn admit(&mut self, payload: &HandoverPayload, current_tick: u64) -> EgressOutcome;

    /// Complete an admission after transit delay.
    fn on_arrival(&mut self, payload: &HandoverPayload, arrival_tick: u64);

    /// Total accepted admissions.
    fn accepted_count(&self) -> u64;

    /// Total boarding hold occurrences.
    fn boarding_hold_count(&self) -> u64;
}

/// A standard immediate egress sink (e.g. routine discharge home or outpatients).
#[derive(Clone, Debug, Default)]
pub struct DirectEgressSink {
    name: String,
    accepted: u64,
}

impl DirectEgressSink {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            accepted: 0,
        }
    }
}

impl EgressSink for DirectEgressSink {
    fn name(&self) -> &str {
        &self.name
    }

    fn admit(&mut self, payload: &HandoverPayload, current_tick: u64) -> EgressOutcome {
        self.accepted += 1;
        EgressOutcome::Accepted {
            arrival_tick: current_tick + payload.transit_ticks,
        }
    }

    fn on_arrival(&mut self, _payload: &HandoverPayload, _arrival_tick: u64) {}

    fn accepted_count(&self) -> u64 {
        self.accepted
    }

    fn boarding_hold_count(&self) -> u64 {
        0
    }
}

/// A capacity-constrained egress sink modeling boarding backpressure (e.g. ICU or Postnatal Ward).
#[derive(Clone, Debug)]
pub struct CapacityConstrainedEgressSink {
    name: String,
    capacity: u32,
    current_occupancy: u32,
    accepted: u64,
    boarding_holds: u64,
}

impl CapacityConstrainedEgressSink {
    pub fn new(name: impl Into<String>, capacity: u32) -> Self {
        Self {
            name: name.into(),
            capacity,
            current_occupancy: 0,
            accepted: 0,
            boarding_holds: 0,
        }
    }

    pub fn release_occupant(&mut self) -> bool {
        if self.current_occupancy > 0 {
            self.current_occupancy -= 1;
            true
        } else {
            false
        }
    }
}

impl EgressSink for CapacityConstrainedEgressSink {
    fn name(&self) -> &str {
        &self.name
    }

    fn admit(&mut self, payload: &HandoverPayload, current_tick: u64) -> EgressOutcome {
        if self.current_occupancy < self.capacity {
            self.current_occupancy += 1;
            self.accepted += 1;
            EgressOutcome::Accepted {
                arrival_tick: current_tick + payload.transit_ticks,
            }
        } else {
            self.boarding_holds += 1;
            EgressOutcome::BoardingHold {
                reason: format!(
                    "{}: bed capacity exhausted ({}/{})",
                    self.name, self.current_occupancy, self.capacity
                ),
                retry_at_tick: current_tick + 300, // Retry in 5 minutes (300 ticks)
            }
        }
    }

    fn on_arrival(&mut self, _payload: &HandoverPayload, _arrival_tick: u64) {}

    fn accepted_count(&self) -> u64 {
        self.accepted
    }

    fn boarding_hold_count(&self) -> u64 {
        self.boarding_holds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capacity_constrained_egress_backpressure() {
        let mut sink = CapacityConstrainedEgressSink::new("postnatal_ward", 1);

        let p1 = HandoverPayload {
            patient_id: "maternal_01".into(),
            source_unit: "birthing_suite".into(),
            target_unit: "postnatal_ward".into(),
            departure_tick: 100,
            transit_ticks: 60,
            modality: TransportModality::InternalTransit,
            crew: CrewStream::Unescorted,
            clinical_summary: "Uncomplicated vaginal delivery".into(),
        };

        let p2 = HandoverPayload {
            patient_id: "maternal_02".into(),
            source_unit: "birthing_suite".into(),
            target_unit: "postnatal_ward".into(),
            departure_tick: 110,
            transit_ticks: 60,
            modality: TransportModality::InternalTransit,
            crew: CrewStream::Unescorted,
            clinical_summary: "Elective caesarean delivery".into(),
        };

        // First patient accepted
        let outcome1 = sink.admit(&p1, 100);
        assert_eq!(outcome1, EgressOutcome::Accepted { arrival_tick: 160 });
        assert_eq!(sink.accepted_count(), 1);

        // Second patient rejected with boarding hold because capacity is full
        let outcome2 = sink.admit(&p2, 110);
        match outcome2 {
            EgressOutcome::BoardingHold { retry_at_tick, .. } => {
                assert_eq!(retry_at_tick, 410);
            }
            _ => panic!("Expected boarding hold"),
        }
        assert_eq!(sink.boarding_hold_count(), 1);

        // Discharge occupant, now p2 can be admitted
        assert!(sink.release_occupant());
        let outcome3 = sink.admit(&p2, 410);
        assert_eq!(outcome3, EgressOutcome::Accepted { arrival_tick: 470 });
        assert_eq!(sink.accepted_count(), 2);
    }
}
