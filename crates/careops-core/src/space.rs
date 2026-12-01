//! Capability-based physical space and equipment modeling.
//!
//! Rather than rigid hospital bay typings, spaces declare capability sets
//! (e.g., resuscitation, monitoring, birthing pool, operative delivery)
//! allowing clinical pathways to match demand against capability inventory.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Physical space capability tag (e.g. "resuscitation", "monitoring", "negative_pressure", "birthing_pool").
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct SpaceCapability(pub String);

impl<T: Into<String>> From<T> for SpaceCapability {
    fn from(s: T) -> Self {
        Self(s.into())
    }
}

/// Clinical equipment capability tag (e.g. "ventilator", "ultrasound", "infusion_pump", "infant_resuscitaire").
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct EquipmentCapability(pub String);

impl<T: Into<String>> From<T> for EquipmentCapability {
    fn from(s: T) -> Self {
        Self(s.into())
    }
}

/// A composite set of space and equipment capabilities required or provided.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilitySet {
    pub spaces: BTreeSet<SpaceCapability>,
    pub equipment: BTreeSet<EquipmentCapability>,
}

impl CapabilitySet {
    /// Create an empty capability set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a space capability requirement or provision.
    pub fn with_space(mut self, cap: impl Into<SpaceCapability>) -> Self {
        self.spaces.insert(cap.into());
        self
    }

    /// Add an equipment capability requirement or provision.
    pub fn with_equipment(mut self, cap: impl Into<EquipmentCapability>) -> Self {
        self.equipment.insert(cap.into());
        self
    }

    /// Check if this capability set satisfies all requirements of another capability set.
    pub fn satisfies(&self, required: &CapabilitySet) -> bool {
        required.spaces.is_subset(&self.spaces) && required.equipment.is_subset(&self.equipment)
    }
}

/// Profile of a physical space in a clinical facility.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceProfile {
    /// Unique space identifier (e.g. "room_ldr_01", "theatre_acute_01").
    pub space_id: String,
    /// Human-readable space name or label.
    pub name: String,
    /// Concurrent patient capacity (usually 1, or multiple for bays/lounges).
    pub capacity: u32,
    /// Declared capabilities of this space.
    pub capabilities: CapabilitySet,
}

impl SpaceProfile {
    pub fn new(
        space_id: impl Into<String>,
        name: impl Into<String>,
        capacity: u32,
        capabilities: CapabilitySet,
    ) -> Self {
        Self {
            space_id: space_id.into(),
            name: name.into(),
            capacity,
            capabilities,
        }
    }
}

/// Space allocation and capability matching registry.
#[derive(Clone, Debug, Default)]
pub struct SpaceRegistry {
    spaces: BTreeMap<String, SpaceProfile>,
    active_occupancy: BTreeMap<String, u32>,
}

impl SpaceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a physical space profile.
    pub fn register(&mut self, profile: SpaceProfile) {
        self.spaces.insert(profile.space_id.clone(), profile);
    }

    /// Available spaces that satisfy the required capability set and have remaining capacity.
    pub fn find_available(&self, required: &CapabilitySet) -> Vec<&SpaceProfile> {
        self.spaces
            .values()
            .filter(|space| {
                let current = self
                    .active_occupancy
                    .get(&space.space_id)
                    .copied()
                    .unwrap_or(0);
                current < space.capacity && space.capabilities.satisfies(required)
            })
            .collect()
    }

    /// Allocate a space satisfying the required capabilities.
    pub fn allocate(&mut self, required: &CapabilitySet) -> Option<String> {
        let space_id = self
            .find_available(required)
            .first()
            .map(|s| s.space_id.clone())?;

        let entry = self.active_occupancy.entry(space_id.clone()).or_insert(0);
        *entry += 1;
        Some(space_id)
    }

    /// Release an occupied space slot.
    pub fn release(&mut self, space_id: &str) -> bool {
        if let Some(current) = self.active_occupancy.get_mut(space_id) {
            if *current > 0 {
                *current -= 1;
                return true;
            }
        }
        false
    }

    /// Current occupancy of a space.
    pub fn occupancy(&self, space_id: &str) -> u32 {
        self.active_occupancy.get(space_id).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capability_matching_and_allocation() {
        let mut reg = SpaceRegistry::new();

        let ldr_caps = CapabilitySet::new()
            .with_space("birthing")
            .with_space("monitoring")
            .with_equipment("infant_resuscitaire");

        let theatre_caps = CapabilitySet::new()
            .with_space("operative_delivery")
            .with_space("general_anaesthesia")
            .with_equipment("ventilator");

        reg.register(SpaceProfile::new("LDR_1", "Birthing Suite 1", 1, ldr_caps));
        reg.register(SpaceProfile::new(
            "OT_1",
            "Acute Theatre 1",
            1,
            theatre_caps,
        ));

        let birth_need = CapabilitySet::new()
            .with_space("birthing")
            .with_equipment("infant_resuscitaire");

        assert_eq!(reg.allocate(&birth_need), Some("LDR_1".to_string()));
        // LDR_1 is now full (capacity 1)
        assert_eq!(reg.allocate(&birth_need), None);

        // Release space
        assert!(reg.release("LDR_1"));
        assert_eq!(reg.allocate(&birth_need), Some("LDR_1".to_string()));
    }
}
