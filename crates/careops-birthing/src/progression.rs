//! Physiological labor progression state machine and competing risks.
//!
//! Models progression across Antenatal Triage, Latent/IOL phase, Active First Stage,
//! Second Stage pushing/delivery, and Third Stage placental recovery, alongside
//! stochastic escalation hazards (augmentation, epidural, emergency caesarean).

use serde::{Deserialize, Serialize};

/// Physiological stage of labor.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LaborStage {
    /// Initial presentation and CTG/vital sign triage check.
    AntenatalTriage,
    /// Latent labor phase or induction of labor cervical priming.
    LatentOrInduction,
    /// Active First Stage established labor (cervical dilation 4-10 cm).
    ActiveFirstStage,
    /// Second Stage active maternal pushing and infant delivery.
    SecondStageDelivery,
    /// Third Stage placental expulsion and immediate postpartum recovery.
    ThirdStageRecovery,
    /// Acute operative delivery in theatre (Emergency Caesarean).
    AcuteOperativeDelivery,
    /// Completed episode; departed birthing suite.
    DischargedOrTransferred,
}

/// Parity category of the laboring mother.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Parity {
    Primiparous,
    Multiparous,
}

/// Clinical intervention status during labor.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct LaborInterventions {
    pub induction_performed: bool,
    pub epidural_analgesia: bool,
    pub oxytocin_augmentation: bool,
    pub continuous_ctg_monitoring: bool,
    pub water_immersion_used: bool,
    pub instrumental_assistance: bool,
    pub acute_cs_cat1_escalated: bool,
    pub acute_cs_cat2_escalated: bool,
    pub postpartum_hemorrhage: bool,
}

/// Profile of a laboring mother progressing through the suite.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MaternalPatient {
    pub patient_id: String,
    pub arrival_tick: u64,
    pub parity: Parity,
    pub current_stage: LaborStage,
    pub stage_start_tick: u64,
    pub interventions: LaborInterventions,
    pub allocated_space_id: Option<String>,
    pub allocated_midwife_id: Option<String>,
}

impl MaternalPatient {
    pub fn new(patient_id: impl Into<String>, arrival_tick: u64, parity: Parity) -> Self {
        Self {
            patient_id: patient_id.into(),
            arrival_tick,
            parity,
            current_stage: LaborStage::AntenatalTriage,
            stage_start_tick: arrival_tick,
            interventions: LaborInterventions::default(),
            allocated_space_id: None,
            allocated_midwife_id: None,
        }
    }

    /// Advance patient to next labor stage.
    pub fn transition_to(&mut self, next: LaborStage, current_tick: u64) {
        self.current_stage = next;
        self.stage_start_tick = current_tick;
    }

    /// Check if patient is in active labor requiring dedicated 1:1 midwifery care.
    pub fn requires_one_to_one_midwife(&self) -> bool {
        matches!(
            self.current_stage,
            LaborStage::ActiveFirstStage | LaborStage::SecondStageDelivery
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maternal_patient_progression_and_staffing_requirements() {
        let mut patient = MaternalPatient::new("mother_01", 100, Parity::Primiparous);
        assert_eq!(patient.current_stage, LaborStage::AntenatalTriage);
        assert!(!patient.requires_one_to_one_midwife());

        patient.transition_to(LaborStage::ActiveFirstStage, 1000);
        assert!(patient.requires_one_to_one_midwife());

        patient.transition_to(LaborStage::SecondStageDelivery, 20000);
        assert!(patient.requires_one_to_one_midwife());

        patient.transition_to(LaborStage::ThirdStageRecovery, 24000);
        assert!(!patient.requires_one_to_one_midwife());
    }
}
