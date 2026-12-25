//! Integrated Birthing Suite discrete-event simulation engine.
//!
//! Orchestrates patient arrivals, physiological labor progression, space capabilities,
//! 1:1 midwifery staffing, acute escalation, dynamic neonatal spawning, and egress routing.

use crate::escalation::AcuteEscalationRecord;
use crate::neonate::NeonatePatient;
use crate::parameters::PerinatalParameters;
use crate::progression::{LaborStage, MaternalPatient, Parity};
use crate::spaces::BirthingSpaceTracker;
use crate::staffing::BirthingStaffCoordinator;
use careops_core::{
    CapabilitySet, CrewStream, DirectEgressSink, EgressOutcome, EgressSink, HandoverPayload,
    NeonatalBirthRecord, SiteProfile, TransportModality,
};
use kairo_ecs_rng::DeterministicStream;
use serde::{Deserialize, Serialize};

/// Birthing suite simulation configuration.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BirthingScenarioConfig {
    pub scenario_id: String,
    pub name: String,
    pub horizon_ticks: u64,
    pub seed: u64,
    pub parameters: PerinatalParameters,
    pub site: SiteProfile,
}

/// Simulation run metrics and outcome summary.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct BirthingSimulationSummary {
    pub total_maternal_admissions: u64,
    pub total_births_delivered: u64,
    pub total_neonates_spawned: u64,
    pub total_emergency_cs_cat1: u64,
    pub cat1_breaches: u64,
    pub total_emergency_cs_cat2: u64,
    pub total_epidurals: u64,
    pub total_augmentations: u64,
    pub total_scn_admissions: u64,
    pub total_postnatal_transfers: u64,
    pub total_theatre_transfers: u64,
    pub peak_midwives_in_1to1_care: usize,
}

/// Runtime engine for the birthing suite.
pub struct BirthingSimulationEngine {
    config: BirthingScenarioConfig,
    rng: DeterministicStream,
    spaces: BirthingSpaceTracker,
    staff: BirthingStaffCoordinator,
    current_tick: u64,
    postnatal_sink: Box<dyn EgressSink>,
    theatre_sink: Box<dyn EgressSink>,
    scn_sink: Box<dyn EgressSink>,
    retrieval_sink: Box<dyn EgressSink>,
    active_mothers: Vec<MaternalPatient>,
    spawned_neonates: Vec<NeonatePatient>,
    birth_records: Vec<NeonatalBirthRecord>,
    escalations: Vec<AcuteEscalationRecord>,
    summary: BirthingSimulationSummary,
}

impl BirthingSimulationEngine {
    pub fn new(config: BirthingScenarioConfig) -> Self {
        let rng = DeterministicStream::new(config.seed);
        let mut spaces = BirthingSpaceTracker::new(1800); // 30-min cleaning
        for space in &config.site.spaces {
            spaces.register_room(space.clone());
        }

        let midwives = config
            .site
            .staffing_pools
            .get("midwife")
            .copied()
            .unwrap_or(8);
        let obstetricians = config
            .site
            .staffing_pools
            .get("consultant_obstetrician")
            .copied()
            .unwrap_or(2);
        let anaesthetists = config
            .site
            .staffing_pools
            .get("consultant_anaesthetist")
            .copied()
            .unwrap_or(2);
        let pediatricians = config
            .site
            .staffing_pools
            .get("consultant_pediatrician")
            .copied()
            .unwrap_or(2);

        let staff =
            BirthingStaffCoordinator::new(midwives, obstetricians, anaesthetists, pediatricians);

        Self {
            config,
            rng,
            spaces,
            staff,
            current_tick: 0,
            postnatal_sink: Box::new(DirectEgressSink::new("postnatal_ward")),
            theatre_sink: Box::new(DirectEgressSink::new("operating_theatres")),
            scn_sink: Box::new(DirectEgressSink::new("special_care_nursery")),
            retrieval_sink: Box::new(DirectEgressSink::new("aeromedical_retrieval")),
            active_mothers: Vec::new(),
            spawned_neonates: Vec::new(),
            birth_records: Vec::new(),
            escalations: Vec::new(),
            summary: BirthingSimulationSummary::default(),
        }
    }

    /// Admit a new laboring mother.
    pub fn admit_mother(&mut self, patient_id: impl Into<String>, parity: Parity) {
        let id = patient_id.into();
        let patient = MaternalPatient::new(id, self.current_tick, parity);
        self.active_mothers.push(patient);
        self.summary.total_maternal_admissions += 1;
    }

    /// Step simulation and process active mothers.
    pub fn step(&mut self, step_ticks: u64) {
        self.current_tick += step_ticks;
        self.spaces.update_cleaning_statuses(self.current_tick);

        let mut completed_indices = Vec::new();

        for i in 0..self.active_mothers.len() {
            let mother = &mut self.active_mothers[i];
            let elapsed_in_stage = self.current_tick.saturating_sub(mother.stage_start_tick);

            match mother.current_stage {
                LaborStage::AntenatalTriage => {
                    // Check into room after 15 min triage
                    if elapsed_in_stage >= 900 {
                        let need = CapabilitySet::new().with_space("labour_delivery");
                        if let Some(space_id) = self.spaces.allocate_room(&need) {
                            mother.allocated_space_id = Some(space_id);
                            mother.transition_to(LaborStage::ActiveFirstStage, self.current_tick);
                        }
                    }
                }
                LaborStage::LatentOrInduction => {
                    let latent_duration = match mother.parity {
                        Parity::Primiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .primiparous
                                .latent_phase_ticks
                        }
                        Parity::Multiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .multiparous
                                .latent_phase_ticks
                        }
                    };
                    if elapsed_in_stage >= latent_duration {
                        mother.transition_to(LaborStage::ActiveFirstStage, self.current_tick);
                    }
                }
                LaborStage::ActiveFirstStage => {
                    // Requires 1:1 midwife
                    if mother.allocated_midwife_id.is_none() {
                        if let Some(midwife_id) = self
                            .staff
                            .allocate_active_labor_midwife(&mother.patient_id, self.current_tick)
                        {
                            mother.allocated_midwife_id = Some(midwife_id);
                            if self.staff.active_one_to_one_count()
                                > self.summary.peak_midwives_in_1to1_care
                            {
                                self.summary.peak_midwives_in_1to1_care =
                                    self.staff.active_one_to_one_count();
                            }
                        }
                    }

                    let target_duration = match mother.parity {
                        Parity::Primiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .primiparous
                                .active_first_stage_ticks
                        }
                        Parity::Multiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .multiparous
                                .active_first_stage_ticks
                        }
                    };

                    if elapsed_in_stage >= target_duration {
                        mother.transition_to(LaborStage::SecondStageDelivery, self.current_tick);
                    }
                }
                LaborStage::SecondStageDelivery => {
                    let target_duration = match mother.parity {
                        Parity::Primiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .primiparous
                                .second_stage_pushing_ticks
                        }
                        Parity::Multiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .multiparous
                                .second_stage_pushing_ticks
                        }
                    };

                    if elapsed_in_stage >= target_duration {
                        // Delivery Event! Dynamically spawn neonate
                        let (neonate, birth_record) = NeonatePatient::spawn_at_delivery(
                            &mother.patient_id,
                            1,
                            self.current_tick,
                            9,
                            10,
                            3400,
                            false,
                            false,
                        );

                        self.spawned_neonates.push(neonate);
                        self.birth_records.push(birth_record);
                        self.summary.total_births_delivered += 1;
                        self.summary.total_neonates_spawned += 1;

                        mother.transition_to(LaborStage::ThirdStageRecovery, self.current_tick);
                    }
                }
                LaborStage::ThirdStageRecovery => {
                    let target_duration = match mother.parity {
                        Parity::Primiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .primiparous
                                .third_stage_placenta_ticks
                        }
                        Parity::Multiparous => {
                            self.config
                                .parameters
                                .stage_durations
                                .multiparous
                                .third_stage_placenta_ticks
                        }
                    };

                    if elapsed_in_stage >= target_duration {
                        // Release 1:1 midwife
                        self.staff.release_active_labor_midwife(&mother.patient_id);
                        mother.allocated_midwife_id = None;

                        // Route mother and infant to Postnatal Ward sink
                        let handover = HandoverPayload {
                            patient_id: mother.patient_id.clone(),
                            source_unit: "birthing_suite".into(),
                            target_unit: "postnatal_ward".into(),
                            departure_tick: self.current_tick,
                            transit_ticks: 300,
                            modality: TransportModality::InternalTransit,
                            crew: CrewStream::Unescorted,
                            clinical_summary: "Normal delivery with healthy newborn".into(),
                        };

                        match self.postnatal_sink.admit(&handover, self.current_tick) {
                            EgressOutcome::Accepted { .. } => {
                                if let Some(space_id) = &mother.allocated_space_id {
                                    self.spaces.vacate_room(space_id, self.current_tick);
                                }
                                mother.transition_to(
                                    LaborStage::DischargedOrTransferred,
                                    self.current_tick,
                                );
                                self.summary.total_postnatal_transfers += 1;
                                completed_indices.push(i);
                            }
                            EgressOutcome::BoardingHold { .. } => {
                                if let Some(space_id) = &mother.allocated_space_id {
                                    self.spaces.mark_boarding_hold(space_id);
                                }
                            }
                            EgressOutcome::Rejected { .. } => {}
                        }
                    }
                }
                LaborStage::AcuteOperativeDelivery | LaborStage::DischargedOrTransferred => {
                    completed_indices.push(i);
                }
            }
        }

        // Remove completed mothers in reverse order
        for idx in completed_indices.into_iter().rev() {
            if idx < self.active_mothers.len()
                && self.active_mothers[idx].current_stage == LaborStage::DischargedOrTransferred
            {
                self.active_mothers.remove(idx);
            }
        }
    }

    /// Run simulation until configured horizon.
    pub fn run_to_horizon(&mut self) -> &BirthingSimulationSummary {
        let step_size = 60; // 1-minute steps
        while self.current_tick < self.config.horizon_ticks {
            self.step(step_size);
        }
        &self.summary
    }

    /// Access summary metrics.
    pub fn summary(&self) -> &BirthingSimulationSummary {
        &self.summary
    }

    /// Trigger an acute Category 1 Emergency Caesarean escalation.
    pub fn trigger_cat1_escalation(&mut self, patient_id: &str) -> Option<&AcuteEscalationRecord> {
        let mother = self
            .active_mothers
            .iter_mut()
            .find(|m| m.patient_id == patient_id)?;
        mother.interventions.acute_cs_cat1_escalated = true;
        mother.transition_to(LaborStage::AcuteOperativeDelivery, self.current_tick);

        let mut rec = AcuteEscalationRecord::new_cat1(patient_id, self.current_tick);
        let handover = HandoverPayload {
            patient_id: patient_id.to_string(),
            source_unit: "birthing_suite".into(),
            target_unit: "operating_theatres".into(),
            departure_tick: self.current_tick,
            transit_ticks: 300,
            modality: TransportModality::InternalTransit,
            crew: CrewStream::MedicalRetrievalTeam,
            clinical_summary: "Crash Category 1 Emergency Caesarean".into(),
        };

        if let EgressOutcome::Accepted { arrival_tick } =
            self.theatre_sink.admit(&handover, self.current_tick)
        {
            rec.arrival_in_theatre_tick = Some(arrival_tick);
            rec.complete_delivery(arrival_tick + 900); // 15 min incision to delivery
            if rec.breached {
                self.summary.cat1_breaches += 1;
            }
        }

        self.summary.total_emergency_cs_cat1 += 1;
        self.summary.total_theatre_transfers += 1;
        self.escalations.push(rec);
        self.escalations.last()
    }

    /// Access simulation RNG stream.
    pub fn rng(&self) -> &DeterministicStream {
        &self.rng
    }

    /// Access escalations log.
    pub fn escalations(&self) -> &[AcuteEscalationRecord] {
        &self.escalations
    }

    /// Access spawned neonates.
    pub fn spawned_neonates(&self) -> &[NeonatePatient] {
        &self.spawned_neonates
    }

    /// Access theatre egress sink.
    pub fn theatre_sink(&self) -> &dyn EgressSink {
        &*self.theatre_sink
    }

    /// Access SCN egress sink.
    pub fn scn_sink(&self) -> &dyn EgressSink {
        &*self.scn_sink
    }

    /// Access retrieval egress sink.
    pub fn retrieval_sink(&self) -> &dyn EgressSink {
        &*self.retrieval_sink
    }

    /// Access birth records.
    pub fn birth_records(&self) -> &[NeonatalBirthRecord] {
        &self.birth_records
    }
}
