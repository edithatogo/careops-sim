//! Acute escalation, Category 1 Emergency Caesarean, and preemption protocols.
//!
//! Models emergency escalation for acute fetal or maternal distress with a
//! strict 30-minute decision-to-delivery target window.

use careops_core::{DomainPriorityCategory, PriorityRecord};
use serde::{Deserialize, Serialize};

/// Target maximum decision-to-delivery interval in simulation ticks (30 minutes = 1,800 seconds).
pub const CAT1_DECISION_TO_DELIVERY_TARGET_TICKS: u64 = 1800;

/// Target maximum decision-to-delivery interval for Category 2 (75 minutes = 4,500 seconds).
pub const CAT2_DECISION_TO_DELIVERY_TARGET_TICKS: u64 = 4500;

/// Acute escalation record tracking decision-to-incision intervals and breach status.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AcuteEscalationRecord {
    pub patient_id: String,
    pub priority: PriorityRecord,
    pub decision_tick: u64,
    pub arrival_in_theatre_tick: Option<u64>,
    pub delivery_tick: Option<u64>,
    pub target_window_ticks: u64,
    pub breached: bool,
    pub breach_delay_ticks: u64,
}

impl AcuteEscalationRecord {
    pub fn new_cat1(patient_id: impl Into<String>, decision_tick: u64) -> Self {
        let priority = PriorityRecord::new(
            "Cat1_CS",
            DomainPriorityCategory::AcuteTheatre,
            "Crash Emergency Caesarean Section",
            5,
            CAT1_DECISION_TO_DELIVERY_TARGET_TICKS,
            12.0,
        );

        Self {
            patient_id: patient_id.into(),
            priority,
            decision_tick,
            arrival_in_theatre_tick: None,
            delivery_tick: None,
            target_window_ticks: CAT1_DECISION_TO_DELIVERY_TARGET_TICKS,
            breached: false,
            breach_delay_ticks: 0,
        }
    }

    pub fn new_cat2(patient_id: impl Into<String>, decision_tick: u64) -> Self {
        let priority = PriorityRecord::new(
            "Cat2_CS",
            DomainPriorityCategory::AcuteTheatre,
            "Urgent Emergency Caesarean Section",
            4,
            CAT2_DECISION_TO_DELIVERY_TARGET_TICKS,
            4.0,
        );

        Self {
            patient_id: patient_id.into(),
            priority,
            decision_tick,
            arrival_in_theatre_tick: None,
            delivery_tick: None,
            target_window_ticks: CAT2_DECISION_TO_DELIVERY_TARGET_TICKS,
            breached: false,
            breach_delay_ticks: 0,
        }
    }

    /// Record delivery completion and evaluate target window breach.
    pub fn complete_delivery(&mut self, delivery_tick: u64) {
        self.delivery_tick = Some(delivery_tick);
        let elapsed = delivery_tick.saturating_sub(self.decision_tick);
        if elapsed > self.target_window_ticks {
            self.breached = true;
            self.breach_delay_ticks = elapsed - self.target_window_ticks;
        } else {
            self.breached = false;
            self.breach_delay_ticks = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cat1_escalation_target_and_breach() {
        let mut rec = AcuteEscalationRecord::new_cat1("mother_01", 1000);
        assert_eq!(rec.target_window_ticks, 1800);

        // Delivered in 25 minutes (1,500s) -> within target
        rec.complete_delivery(2500);
        assert!(!rec.breached);
        assert_eq!(rec.breach_delay_ticks, 0);

        // Delivered in 40 minutes (2,400s) -> breached by 10 minutes (600s)
        let mut rec2 = AcuteEscalationRecord::new_cat1("mother_02", 1000);
        rec2.complete_delivery(3400);
        assert!(rec2.breached);
        assert_eq!(rec2.breach_delay_ticks, 600);
    }
}
