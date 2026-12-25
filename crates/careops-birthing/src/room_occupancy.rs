//! Capability-based birthing spaces, room turnover, and cleaning state management.
//!
//! Models LDR suites, water immersion suites, high-risk continuous CTG monitoring,
//! and infant resuscitation stations using `careops-core::SpaceRegistry`.

use careops_core::{CapabilitySet, SpaceProfile, SpaceRegistry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Status of a physical birthing room.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomOccupancyStatus {
    /// Room is clean, equipped, and immediately available for admission.
    Available,
    /// Room is actively occupied by a laboring patient.
    Occupied,
    /// Patient has departed; room undergoing terminal infection-control cleaning.
    CleaningInProgress { available_at_tick: u64 },
    /// Labor complete, but patient cannot depart because downstream postnatal ward is full (boarding block).
    BoardingHold,
}

/// Specialized birthing room state tracker.
#[derive(Clone, Debug)]
pub struct BirthingSpaceTracker {
    registry: SpaceRegistry,
    room_states: BTreeMap<String, RoomOccupancyStatus>,
    cleaning: BTreeMap<String, Vec<u64>>,
    cleaning_duration_ticks: u64,
}

impl BirthingSpaceTracker {
    pub fn new(cleaning_duration_ticks: u64) -> Self {
        Self {
            registry: SpaceRegistry::new(),
            room_states: BTreeMap::new(),
            cleaning: BTreeMap::new(),
            cleaning_duration_ticks,
        }
    }

    /// Register a space profile and set status to Available.
    pub fn register_room(&mut self, profile: SpaceProfile) {
        let id = profile.space_id.clone();
        self.registry.register(profile);
        self.room_states.insert(id, RoomOccupancyStatus::Available);
    }

    /// Check if room has completed cleaning and return it to Available.
    pub fn update_cleaning_statuses(&mut self, current_tick: u64) {
        self.cleaning.retain(|id, deadlines| {
            deadlines.retain(|deadline| {
                if *deadline > current_tick {
                    return true;
                }
                self.registry.release(id);
                false
            });
            if self.registry.occupancy(id) == 0 {
                self.room_states
                    .insert(id.clone(), RoomOccupancyStatus::Available);
            }
            !deadlines.is_empty()
        });
    }

    /// Allocate a room matching the required capabilities.
    pub fn allocate_room(&mut self, required: &CapabilitySet) -> Option<String> {
        let space_id = self.registry.allocate(required)?;
        self.room_states
            .insert(space_id.clone(), RoomOccupancyStatus::Occupied);
        Some(space_id)
    }

    /// Discharge patient from room and initiate terminal cleaning.
    pub fn vacate_room(&mut self, space_id: &str, current_tick: u64) {
        let occupied = self.registry.occupancy(space_id) as usize;
        if occupied > self.cleaning.get(space_id).map_or(0, Vec::len) {
            self.cleaning
                .entry(space_id.to_owned())
                .or_default()
                .push(current_tick.saturating_add(self.cleaning_duration_ticks));
        }
    }

    /// Mark room as held in boarding block because downstream ward is full.
    pub fn mark_boarding_hold(&mut self, space_id: &str) {
        self.room_states
            .insert(space_id.to_string(), RoomOccupancyStatus::BoardingHold);
    }

    /// Get current state of a room.
    pub fn room_state(&self, space_id: &str) -> Option<RoomOccupancyStatus> {
        if let Some(&available_at_tick) = self
            .cleaning
            .get(space_id)
            .filter(|deadlines| deadlines.len() == self.registry.occupancy(space_id) as usize)
            .and_then(|deadlines| deadlines.iter().min())
        {
            return Some(RoomOccupancyStatus::CleaningInProgress { available_at_tick });
        }
        self.room_states.get(space_id).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_birthing_room_lifecycle_and_cleaning() {
        let mut tracker = BirthingSpaceTracker::new(1800); // 30-min cleaning

        let ldr = SpaceProfile::new(
            "LDR_01",
            "LDR Suite 1",
            1,
            CapabilitySet::new()
                .with_space("birthing")
                .with_equipment("infant_resuscitaire"),
        );
        tracker.register_room(ldr);

        let need = CapabilitySet::new().with_space("birthing");

        // Allocate room
        let room = tracker.allocate_room(&need).expect("allocate room");
        assert_eq!(room, "LDR_01");
        assert_eq!(
            tracker.room_state("LDR_01"),
            Some(RoomOccupancyStatus::Occupied)
        );

        // Vacate room -> cleaning in progress
        tracker.vacate_room("LDR_01", 1000);
        assert_eq!(
            tracker.room_state("LDR_01"),
            Some(RoomOccupancyStatus::CleaningInProgress {
                available_at_tick: 2800
            })
        );

        // Before cleaning finishes, allocation fails
        tracker.update_cleaning_statuses(2000);
        assert_eq!(tracker.allocate_room(&need), None);
        assert_eq!(
            tracker.room_state("LDR_01"),
            Some(RoomOccupancyStatus::CleaningInProgress {
                available_at_tick: 2800
            })
        );

        // After cleaning finishes, room becomes Available again
        tracker.update_cleaning_statuses(2800);
        assert_eq!(
            tracker.room_state("LDR_01"),
            Some(RoomOccupancyStatus::Available)
        );
        assert_eq!(tracker.allocate_room(&need).as_deref(), Some("LDR_01"));
    }

    #[test]
    fn cleaning_releases_each_slot_at_its_own_deadline() {
        let mut tracker = BirthingSpaceTracker::new(10);
        let need = CapabilitySet::new().with_space("birthing");
        tracker.register_room(SpaceProfile::new("A", "Pair", 2, need.clone()));
        tracker.register_room(SpaceProfile::new("B", "Single", 1, need.clone()));
        assert_eq!(tracker.allocate_room(&need).as_deref(), Some("A"));
        assert_eq!(tracker.allocate_room(&need).as_deref(), Some("A"));
        tracker.vacate_room("A", 0);
        tracker.vacate_room("A", 2);
        assert_eq!(tracker.allocate_room(&need).as_deref(), Some("B"));
        tracker.update_cleaning_statuses(9);
        assert_eq!(tracker.allocate_room(&need), None);
        tracker.update_cleaning_statuses(10);
        assert_eq!(tracker.allocate_room(&need).as_deref(), Some("A"));
        assert_eq!(tracker.allocate_room(&need), None);
        tracker.update_cleaning_statuses(12);
        assert_eq!(tracker.allocate_room(&need).as_deref(), Some("A"));
    }
}
