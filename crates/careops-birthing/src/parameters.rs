//! Perinatal parameters calibration and distribution intake.
//!
//! Imports empirical distributions from AIHW and Queensland Perinatal reports
//! covering parity splits, stage durations, and clinical complication rates.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub source: String,
    pub version: String,
    pub notes: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ParitySplit {
    pub primiparous_prob: f64,
    pub multiparous_prob: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PresentationModes {
    pub spontaneous_labor_prob: f64,
    pub induction_of_labor_prob: f64,
    pub elective_caesarean_prob: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ParityStageDurations {
    pub latent_phase_ticks: u64,
    pub active_first_stage_ticks: u64,
    pub second_stage_pushing_ticks: u64,
    pub third_stage_placenta_ticks: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StageDurations {
    pub primiparous: ParityStageDurations,
    pub multiparous: ParityStageDurations,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ComplicationRates {
    pub epidural_rate: f64,
    pub augmentation_rate: f64,
    pub emergency_cs_cat1_rate: f64,
    pub emergency_cs_cat2_rate: f64,
    pub instrumental_delivery_rate: f64,
    pub postpartum_hemorrhage_rate: f64,
    pub neonatal_resuscitation_rate: f64,
    pub special_care_nursery_admission_rate: f64,
}

/// Consolidated perinatal calibration parameter pack.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PerinatalParameters {
    pub provenance: Provenance,
    pub parity_split: ParitySplit,
    pub presentation_modes: PresentationModes,
    pub stage_durations: StageDurations,
    pub complications: ComplicationRates,
}

impl PerinatalParameters {
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let content = fs::read_to_string(path.as_ref()).map_err(|e| {
            format!(
                "Failed to read perinatal parameters {}: {}",
                path.as_ref().display(),
                e
            )
        })?;
        serde_json::from_str(&content).map_err(|e| {
            format!(
                "Failed to parse perinatal parameters JSON {}: {}",
                path.as_ref().display(),
                e
            )
        })
    }

    pub fn validate(&self) -> Result<(), String> {
        let p_sum = self.parity_split.primiparous_prob + self.parity_split.multiparous_prob;
        if (p_sum - 1.0).abs() > 0.01 {
            return Err(format!(
                "Parity probabilities must sum to 1.0, got {}",
                p_sum
            ));
        }

        let m_sum = self.presentation_modes.spontaneous_labor_prob
            + self.presentation_modes.induction_of_labor_prob
            + self.presentation_modes.elective_caesarean_prob;
        if (m_sum - 1.0).abs() > 0.01 {
            return Err(format!(
                "Presentation mode probabilities must sum to 1.0, got {}",
                m_sum
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perinatal_parameter_loading_and_validation() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../model-inputs/birthing/parameters/aus_perinatal_baseline_v1.json");
        assert!(root.exists(), "aus_perinatal_baseline_v1.json must exist");

        let params = PerinatalParameters::load_from_file(&root).expect("load perinatal params");
        assert!(params.validate().is_ok());
        assert_eq!(params.parity_split.primiparous_prob, 0.42);
        assert_eq!(
            params.stage_durations.primiparous.active_first_stage_ticks,
            21600
        );
    }
}
