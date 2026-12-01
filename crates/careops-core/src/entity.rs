//! Linked entity lifecycle and relationship management.
//!
//! Models dynamic entity creation during simulation (e.g. dynamic neonate spawning
//! upon delivery) and joint vs independent trajectory progression.

use serde::{Deserialize, Serialize};

/// Typology of relationship linking two entities.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EntitySpawningRelationship {
    /// Maternal-infant pair resulting from birth event.
    MaternalNeonate,
    /// Patient-carrier transit binding.
    PatientCarrier,
    /// Dependent caregiver accompanying patient.
    CaregiverAccompaniment,
    /// Custom relationship.
    Custom(String),
}

/// Linkage record binding two entities in a simulation run.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedEntityPair {
    /// Identifier of the primary or parent entity (e.g. "mother_1001").
    pub primary_id: String,
    /// Identifier of the linked or spawned entity (e.g. "neonate_1001_a").
    pub linked_id: String,
    /// Nature of the relationship.
    pub relationship: EntitySpawningRelationship,
    /// Simulation tick at which the link was created / spawned.
    pub spawn_tick: u64,
    /// Whether the entities are currently co-located and progressing jointly.
    pub is_co_located: bool,
}

impl LinkedEntityPair {
    pub fn new(
        primary_id: impl Into<String>,
        linked_id: impl Into<String>,
        relationship: EntitySpawningRelationship,
        spawn_tick: u64,
    ) -> Self {
        Self {
            primary_id: primary_id.into(),
            linked_id: linked_id.into(),
            relationship,
            spawn_tick,
            is_co_located: true,
        }
    }

    /// Mark the linked entities as separated (e.g. neonate transferred to SCN while mother in recovery).
    pub fn separate(&mut self) {
        self.is_co_located = false;
    }

    /// Re-join the linked entities (e.g. neonate returned for rooming-in).
    pub fn reunite(&mut self) {
        self.is_co_located = true;
    }
}

/// Specific clinical metadata for maternal-infant pairings.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NeonatalBirthRecord {
    pub mother_id: String,
    pub neonate_id: String,
    pub birth_tick: u64,
    pub gestational_weeks: f32,
    pub birth_weight_grams: u32,
    pub apgar_1min: u8,
    pub apgar_5min: u8,
    pub resuscitation_required: bool,
    pub special_care_nursery_admit: bool,
}

impl NeonatalBirthRecord {
    #[expect(
        clippy::too_many_arguments,
        reason = "Preserve the public birth-record constructor used by existing simulations"
    )]
    pub fn new(
        mother_id: impl Into<String>,
        neonate_id: impl Into<String>,
        birth_tick: u64,
        gestational_weeks: f32,
        birth_weight_grams: u32,
        apgar_1min: u8,
        apgar_5min: u8,
        resuscitation_required: bool,
        special_care_nursery_admit: bool,
    ) -> Self {
        Self {
            mother_id: mother_id.into(),
            neonate_id: neonate_id.into(),
            birth_tick,
            gestational_weeks,
            birth_weight_grams,
            apgar_1min,
            apgar_5min,
            resuscitation_required,
            special_care_nursery_admit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linked_entity_split_and_reunite() {
        let mut pair = LinkedEntityPair::new(
            "mother_01",
            "baby_01",
            EntitySpawningRelationship::MaternalNeonate,
            1200,
        );

        assert!(pair.is_co_located);
        pair.separate();
        assert!(!pair.is_co_located);
        pair.reunite();
        assert!(pair.is_co_located);
    }
}
