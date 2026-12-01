//! Midwifery staffing dynamics, 1:1 active labor allocation, and on-call medical response.
//!
//! Enforces 1-to-1 continuous midwifery care during active labor (Second Stage
//! and active First Stage) and coordinates obstetric, anaesthetic, and pediatric call-ins.

use careops_core::{ProcedureSpec, StaffRequirement, StaffRosterPool, TeamRole};
use serde::{Deserialize, Serialize};

/// Midwife assignment status.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MidwifeAssignment {
    pub midwife_id: String,
    pub patient_id: String,
    pub assigned_at_tick: u64,
}

/// Specialized birthing unit staffing coordinator.
#[derive(Clone, Debug)]
pub struct BirthingStaffCoordinator {
    pool: StaffRosterPool,
    active_one_to_one_assignments: Vec<MidwifeAssignment>,
    total_midwives: u32,
}

impl BirthingStaffCoordinator {
    pub fn new(
        total_midwives: u32,
        obstetricians: u32,
        anaesthetists: u32,
        pediatricians: u32,
    ) -> Self {
        let mut pool = StaffRosterPool::new();
        pool.set_capacity("midwife", total_midwives);
        pool.set_capacity("obstetrician", obstetricians);
        pool.set_capacity("anaesthetist", anaesthetists);
        pool.set_capacity("pediatrician", pediatricians);

        Self {
            pool,
            active_one_to_one_assignments: Vec::new(),
            total_midwives,
        }
    }

    /// Try to allocate dedicated 1:1 midwife for active labor.
    pub fn allocate_active_labor_midwife(
        &mut self,
        patient_id: &str,
        current_tick: u64,
    ) -> Option<String> {
        let midwife_role = TeamRole("midwife".into());
        if self.pool.available(&midwife_role) > 0 {
            let spec = ProcedureSpec::new(
                "one_to_one_care",
                "1:1 Active Labor Midwife",
                0,
                vec![StaffRequirement::new("midwife", 1)],
            );
            if self.pool.allocate_procedure(&spec) {
                let midwife_id =
                    format!("midwife_{}", self.active_one_to_one_assignments.len() + 1);
                self.active_one_to_one_assignments.push(MidwifeAssignment {
                    midwife_id: midwife_id.clone(),
                    patient_id: patient_id.to_string(),
                    assigned_at_tick: current_tick,
                });
                return Some(midwife_id);
            }
        }
        None
    }

    /// Release 1:1 midwife upon completion of active labor or transfer.
    pub fn release_active_labor_midwife(&mut self, patient_id: &str) -> bool {
        if let Some(pos) = self
            .active_one_to_one_assignments
            .iter()
            .position(|a| a.patient_id == patient_id)
        {
            self.active_one_to_one_assignments.remove(pos);
            let spec = ProcedureSpec::new(
                "one_to_one_care",
                "1:1 Active Labor Midwife",
                0,
                vec![StaffRequirement::new("midwife", 1)],
            );
            self.pool.release_procedure(&spec);
            true
        } else {
            false
        }
    }

    /// Number of midwives currently dedicated to 1:1 active labor care.
    pub fn active_one_to_one_count(&self) -> usize {
        self.active_one_to_one_assignments.len()
    }

    /// Available unallocated midwives for new admissions or triage.
    pub fn available_midwives(&self) -> u32 {
        self.pool.available(&TeamRole("midwife".into()))
    }

    /// Total midwives on roster.
    pub fn total_midwives(&self) -> u32 {
        self.total_midwives
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_to_one_midwife_allocation_and_release() {
        let mut coordinator = BirthingStaffCoordinator::new(2, 1, 1, 1);
        assert_eq!(coordinator.available_midwives(), 2);

        // Assign midwife to mother 1
        let _m1 = coordinator
            .allocate_active_labor_midwife("mother_01", 100)
            .expect("assign m1");
        assert_eq!(coordinator.available_midwives(), 1);
        assert_eq!(coordinator.active_one_to_one_count(), 1);

        // Assign midwife to mother 2
        let _m2 = coordinator
            .allocate_active_labor_midwife("mother_02", 200)
            .expect("assign m2");
        assert_eq!(coordinator.available_midwives(), 0);
        assert_eq!(coordinator.active_one_to_one_count(), 2);

        // Mother 3 cannot get a dedicated midwife because pool is exhausted
        assert!(coordinator
            .allocate_active_labor_midwife("mother_03", 300)
            .is_none());

        // Release mother 1
        assert!(coordinator.release_active_labor_midwife("mother_01"));
        assert_eq!(coordinator.available_midwives(), 1);
        assert_eq!(coordinator.active_one_to_one_count(), 1);

        // Mother 3 can now receive a midwife
        assert!(coordinator
            .allocate_active_labor_midwife("mother_03", 400)
            .is_some());
    }
}
