//! Procedural staffing and multi-role team co-allocation engine.
//!
//! Enables complex procedures requiring simultaneous coordinated presence of
//! multiple staff roles (e.g. 1 Midwife + 1 Obstetrician + 1 Anaesthetist).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Clinical staffing role identifier (e.g. "midwife", "obstetrician", "anaesthetist", "nurse").
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct TeamRole(pub String);

impl<T: Into<String>> From<T> for TeamRole {
    fn from(s: T) -> Self {
        Self(s.into())
    }
}

/// Quantity of a specific clinical staff role required for a task or procedure.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StaffRequirement {
    pub role: TeamRole,
    pub count: u32,
}

impl StaffRequirement {
    pub fn new(role: impl Into<TeamRole>, count: u32) -> Self {
        Self {
            role: role.into(),
            count,
        }
    }
}

/// Procedure specification detailing multi-role team requirements and duration.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProcedureSpec {
    pub procedure_id: String,
    pub name: String,
    pub duration_ticks: u64,
    pub required_staff: Vec<StaffRequirement>,
}

impl ProcedureSpec {
    pub fn new(
        procedure_id: impl Into<String>,
        name: impl Into<String>,
        duration_ticks: u64,
        required_staff: Vec<StaffRequirement>,
    ) -> Self {
        Self {
            procedure_id: procedure_id.into(),
            name: name.into(),
            duration_ticks,
            required_staff,
        }
    }
}

/// Staffing pool manager tracking total available and actively allocated staff by role.
#[derive(Clone, Debug, Default)]
pub struct StaffRosterPool {
    total_staff: BTreeMap<TeamRole, u32>,
    allocated_staff: BTreeMap<TeamRole, u32>,
}

impl StaffRosterPool {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set total available staff count for a role.
    pub fn set_capacity(&mut self, role: impl Into<TeamRole>, count: u32) {
        self.total_staff.insert(role.into(), count);
    }

    /// Available unallocated staff for a role.
    pub fn available(&self, role: &TeamRole) -> u32 {
        let total = self.total_staff.get(role).copied().unwrap_or(0);
        let allocated = self.allocated_staff.get(role).copied().unwrap_or(0);
        total.saturating_sub(allocated)
    }

    /// Check if all required staff for a procedure are simultaneously available (AllOf).
    pub fn can_allocate_procedure(&self, spec: &ProcedureSpec) -> bool {
        let mut required = BTreeMap::<&TeamRole, u32>::new();
        for requirement in &spec.required_staff {
            let count = required.entry(&requirement.role).or_default();
            let Some(total) = count.checked_add(requirement.count) else {
                return false;
            };
            *count = total;
        }
        required
            .into_iter()
            .all(|(role, count)| self.available(role) >= count)
    }

    /// Atomically allocate all staff required for a procedure.
    ///
    /// Returns `true` if all staff were successfully allocated, or `false` (with zero state mutation) if any role is unavailable.
    pub fn allocate_procedure(&mut self, spec: &ProcedureSpec) -> bool {
        if !self.can_allocate_procedure(spec) {
            return false;
        }

        for req in &spec.required_staff {
            let entry = self.allocated_staff.entry(req.role.clone()).or_insert(0);
            *entry += req.count;
        }
        true
    }

    /// Release staff previously allocated for a procedure.
    pub fn release_procedure(&mut self, spec: &ProcedureSpec) {
        for req in &spec.required_staff {
            if let Some(entry) = self.allocated_staff.get_mut(&req.role) {
                *entry = entry.saturating_sub(req.count);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_procedure_co_allocation() {
        let mut pool = StaffRosterPool::new();
        pool.set_capacity("midwife", 2);
        pool.set_capacity("obstetrician", 1);
        pool.set_capacity("anaesthetist", 1);

        let acute_cs = ProcedureSpec::new(
            "proc_acute_cs",
            "Emergency Caesarean Section",
            1800,
            vec![
                StaffRequirement::new("midwife", 1),
                StaffRequirement::new("obstetrician", 1),
                StaffRequirement::new("anaesthetist", 1),
            ],
        );

        let normal_birth = ProcedureSpec::new(
            "proc_svd",
            "Spontaneous Vaginal Delivery",
            3600,
            vec![StaffRequirement::new("midwife", 1)],
        );

        // First allocate acute CS
        assert!(pool.allocate_procedure(&acute_cs));
        assert_eq!(pool.available(&TeamRole("midwife".into())), 1);
        assert_eq!(pool.available(&TeamRole("obstetrician".into())), 0);

        // Another acute CS cannot allocate because obstetrician is 0
        assert!(!pool.allocate_procedure(&acute_cs));

        // Normal birth can allocate with remaining midwife
        assert!(pool.allocate_procedure(&normal_birth));
        assert_eq!(pool.available(&TeamRole("midwife".into())), 0);

        // Release acute CS
        pool.release_procedure(&acute_cs);
        assert_eq!(pool.available(&TeamRole("midwife".into())), 1);
        assert_eq!(pool.available(&TeamRole("obstetrician".into())), 1);
    }
}
