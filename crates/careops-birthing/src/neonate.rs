//! Dynamic neonatal entity spawning and dual-patient tracking.
//!
//! Instantiates a new Neonate entity at the delivery event linked to the mother
//! via `careops-core::LinkedEntityPair`, capturing Apgar evaluation and resuscitation.

use careops_core::{EntitySpawningRelationship, LinkedEntityPair, NeonatalBirthRecord};
use serde::{Deserialize, Serialize};

/// Neonate patient entity spawned dynamically upon delivery.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NeonatePatient {
    pub neonate_id: String,
    pub mother_id: String,
    pub birth_tick: u64,
    pub apgar_1min: u8,
    pub apgar_5min: u8,
    pub birth_weight_grams: u32,
    pub required_resuscitation: bool,
    pub admitted_to_scn: bool,
    pub linkage: LinkedEntityPair,
}

impl NeonatePatient {
    /// Instantiate a new neonate entity upon delivery.
    #[expect(
        clippy::too_many_arguments,
        reason = "Preserve the public delivery API used by existing simulations"
    )]
    pub fn spawn_at_delivery(
        mother_id: &str,
        delivery_index: u32,
        birth_tick: u64,
        apgar_1min: u8,
        apgar_5min: u8,
        birth_weight_grams: u32,
        required_resuscitation: bool,
        admitted_to_scn: bool,
    ) -> (Self, NeonatalBirthRecord) {
        let neonate_id = format!("{}_infant_{}", mother_id, delivery_index);
        let linkage = LinkedEntityPair::new(
            mother_id,
            &neonate_id,
            EntitySpawningRelationship::MaternalNeonate,
            birth_tick,
        );

        let record = NeonatalBirthRecord::new(
            mother_id,
            &neonate_id,
            birth_tick,
            39.2, // nominal term gestation
            birth_weight_grams,
            apgar_1min,
            apgar_5min,
            required_resuscitation,
            admitted_to_scn,
        );

        let neonate = Self {
            neonate_id,
            mother_id: mother_id.to_string(),
            birth_tick,
            apgar_1min,
            apgar_5min,
            birth_weight_grams,
            required_resuscitation,
            admitted_to_scn,
            linkage,
        };

        (neonate, record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_neonate_dynamic_spawning() {
        let (baby, record) =
            NeonatePatient::spawn_at_delivery("maternal_101", 1, 32000, 9, 10, 3450, false, false);

        assert_eq!(baby.neonate_id, "maternal_101_infant_1");
        assert_eq!(baby.mother_id, "maternal_101");
        assert_eq!(baby.birth_tick, 32000);
        assert_eq!(record.apgar_5min, 10);
        assert!(baby.linkage.is_co_located);
    }
}
