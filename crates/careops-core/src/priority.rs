//! Universal triage and priority classification contracts.
//!
//! Reconciles emergency (ATS 1-5), operative, elective, and retrieval priorities
//! into a single typed multi-axis framework: Acuity, Target Window, and Preemption Authority.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Clinical domain setting categorization for priority scoring.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainPriorityCategory {
    /// Emergency Department presentation (e.g. ATS 1–5).
    Emergency,
    /// Acute Emergency Operating Theatres (e.g. Cat 1–4).
    AcuteTheatre,
    /// Elective Surgery Waiting List (e.g. Cat 1–3).
    ElectiveSurgery,
    /// Specialist Outpatient Clinic (e.g. CPC Cat 1–3).
    SpecialistOutpatient,
    /// Interfacility and aeromedical retrieval (e.g. Priority 1–3).
    Retrieval,
    /// Custom domain setting.
    Custom(String),
}

/// Universal priority record defining clinical urgency, target windows, and preemption tiers.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PriorityRecord {
    /// Domain-specific numerical or categorical code (e.g. 1 for ATS 1, Cat 1).
    pub code: String,
    /// Domain setting.
    pub setting: DomainPriorityCategory,
    /// Human-readable clinical urgency label.
    pub label: String,
    /// Preemption authority tier (higher number = higher preemption authority).
    /// Tier 5: Crash preemption; Tier 4: Immediate; Tier 3: Priority FIFO; Tier 2: Standard FIFO; Tier 1: Deferrable.
    pub preemption_tier: u8,
    /// Maximum recommended waiting time in simulation ticks before breach.
    pub target_window_ticks: u64,
    /// Clinical hazard weight used for queue breach scoring and objective penalties.
    pub hazard_weight: f64,
}

impl PriorityRecord {
    /// Create a new priority record.
    pub fn new(
        code: impl Into<String>,
        setting: DomainPriorityCategory,
        label: impl Into<String>,
        preemption_tier: u8,
        target_window_ticks: u64,
        hazard_weight: f64,
    ) -> Self {
        Self {
            code: code.into(),
            setting,
            label: label.into(),
            preemption_tier,
            target_window_ticks,
            hazard_weight,
        }
    }

    /// Calculate breach penalty given elapsed waiting ticks.
    ///
    /// If `elapsed_ticks <= target_window_ticks`, penalty is 0.0.
    /// If `elapsed_ticks > target_window_ticks`, penalty scales with overdue duration and hazard weight.
    pub fn calculate_breach_penalty(&self, elapsed_ticks: u64) -> f64 {
        if elapsed_ticks <= self.target_window_ticks {
            0.0
        } else {
            let overdue = (elapsed_ticks - self.target_window_ticks) as f64;
            overdue * self.hazard_weight
        }
    }

    /// Whether this priority level has preemption authority over another priority level.
    pub fn preempts(&self, other: &Self) -> bool {
        self.preemption_tier > other.preemption_tier
    }
}

impl PartialEq for PriorityRecord {
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code
            && self.setting == other.setting
            && self.preemption_tier == other.preemption_tier
            && self.target_window_ticks == other.target_window_ticks
            && (self.hazard_weight - other.hazard_weight).abs() < f64::EPSILON
    }
}

impl Eq for PriorityRecord {}

impl PartialOrd for PriorityRecord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PriorityRecord {
    fn cmp(&self, other: &Self) -> Ordering {
        // Higher preemption tier comes first
        other
            .preemption_tier
            .cmp(&self.preemption_tier)
            // If tied, earlier target window comes first
            .then_with(|| self.target_window_ticks.cmp(&other.target_window_ticks))
            // If tied, higher hazard weight comes first
            .then_with(|| {
                other
                    .hazard_weight
                    .partial_cmp(&self.hazard_weight)
                    .unwrap_or(Ordering::Equal)
            })
            .then_with(|| self.code.cmp(&other.code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_ordering_and_preemption() {
        let p1 = PriorityRecord::new(
            "ATS1",
            DomainPriorityCategory::Emergency,
            "Resus",
            5,
            0,
            10.0,
        );
        let p2 = PriorityRecord::new(
            "ATS2",
            DomainPriorityCategory::Emergency,
            "Emergency",
            4,
            600,
            5.0,
        );
        let p3 = PriorityRecord::new(
            "ATS3",
            DomainPriorityCategory::Emergency,
            "Urgent",
            3,
            1800,
            2.0,
        );

        assert!(p1.preempts(&p2));
        assert!(p2.preempts(&p3));
        assert!(!p3.preempts(&p1));

        assert!(p1 < p2); // In Ord, higher priority comes before lower priority
        assert!(p2 < p3);
    }

    #[test]
    fn test_breach_penalty_calculation() {
        let p = PriorityRecord::new(
            "Cat2",
            DomainPriorityCategory::AcuteTheatre,
            "Urgent Theatre",
            4,
            100,
            2.5,
        );

        assert_eq!(p.calculate_breach_penalty(50), 0.0);
        assert_eq!(p.calculate_breach_penalty(100), 0.0);
        assert_eq!(p.calculate_breach_penalty(110), 25.0);
    }
}
