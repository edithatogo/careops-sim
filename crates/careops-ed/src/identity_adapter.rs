//! Compatibility adapter from the ED v1 `patient_id` field to stable Core IDs.
//!
//! The input/output schema remains v1. The legacy identifier names one synthetic
//! person and that person's ED encounter; it is not a runtime ECS handle.

use std::collections::{BTreeMap, BTreeSet};

use careops_core::identity::{
    EncounterId, IdentityError, PersonEpisodeRegistry, PersonId, PersonSeed, ServiceEpisodeId,
    ServiceEpisodeKind,
};

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdPatientIdentity {
    person_id: PersonId,
    encounter_id: EncounterId,
    episode_id: ServiceEpisodeId,
}

/// Maps legacy ED identifiers to typed identities and owns their active episodes.
#[derive(Clone, Debug, Default)]
pub(crate) struct EdIdentityAdapter {
    identities: BTreeMap<String, EdPatientIdentity>,
    registry: PersonEpisodeRegistry,
}

impl EdIdentityAdapter {
    /// Build the complete mapping before mutating the Core registry.
    pub(crate) fn from_legacy_patient_ids<'a>(
        legacy_ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, IdentityError> {
        let mut seen = BTreeSet::new();
        let mut prepared = Vec::new();
        for legacy_id in legacy_ids {
            if legacy_id.trim().is_empty() || legacy_id.trim() != legacy_id {
                return Err(IdentityError::InvalidIdentifier("legacy_ed_patient_id"));
            }
            if !seen.insert(legacy_id.to_owned()) {
                return Err(IdentityError::InvalidIdentifier(
                    "duplicate_legacy_ed_patient_id",
                ));
            }

            let person_id = PersonId::new(legacy_id.to_owned())?;
            let encounter_id = EncounterId::new(legacy_id.to_owned())?;
            let episode_id = ServiceEpisodeId::new(format!("ed/encounter/{legacy_id}"))?;
            let seed = PersonSeed::new(person_id.clone(), format!("ed/person/{legacy_id}"))?;
            prepared.push((
                legacy_id.to_owned(),
                person_id,
                encounter_id,
                episode_id,
                seed,
            ));
        }

        let mut adapter = Self::default();
        for (legacy_id, person_id, encounter_id, episode_id, seed) in prepared {
            adapter.registry.enter_person(seed)?;
            adapter.registry.open_episode(
                episode_id.clone(),
                person_id.clone(),
                ServiceEpisodeKind::Encounter,
            )?;
            adapter.identities.insert(
                legacy_id,
                EdPatientIdentity {
                    person_id,
                    encounter_id,
                    episode_id,
                },
            );
        }
        Ok(adapter)
    }

    /// Return the established v1 identifier after confirming its typed records.
    pub(crate) fn legacy_patient_id(&self, legacy_id: &str) -> Result<&str, IdentityError> {
        let identity = self
            .identities
            .get(legacy_id)
            .ok_or_else(|| IdentityError::InvalidIdentifier("unknown_legacy_ed_patient_id"))?;
        let person = self
            .registry
            .person(&identity.person_id)
            .ok_or_else(|| IdentityError::MissingPerson(identity.person_id.clone()))?;
        let episode = self
            .registry
            .episode(&identity.episode_id)
            .ok_or_else(|| IdentityError::MissingEpisode(identity.episode_id.clone()))?;
        if episode.person_id() != person.id() {
            return Err(IdentityError::InvalidSnapshot(
                "ED identity adapter episode/person mismatch".to_owned(),
            ));
        }
        Ok(identity.encounter_id.as_str())
    }

    pub(crate) fn close_encounter(&mut self, legacy_id: &str) -> Result<(), IdentityError> {
        let identity = self
            .identities
            .get(legacy_id)
            .ok_or_else(|| IdentityError::InvalidIdentifier("unknown_legacy_ed_patient_id"))?;
        self.registry.close_episode(&identity.episode_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_patient_ids_map_to_distinct_stable_person_and_encounter_records() {
        let adapter =
            EdIdentityAdapter::from_legacy_patient_ids(["patient-1", "patient-2"]).unwrap();
        for id in ["patient-1", "patient-2"] {
            let identity = adapter.identities.get(id).unwrap();
            assert_eq!(identity.person_id.as_str(), id);
            assert_eq!(identity.encounter_id.as_str(), id);
            assert_eq!(adapter.legacy_patient_id(id).unwrap(), id);
            let person = adapter.registry.person(&identity.person_id).unwrap();
            let episode = adapter.registry.episode(&identity.episode_id).unwrap();
            assert_eq!(episode.person_id(), person.id());
            assert_eq!(episode.kind(), ServiceEpisodeKind::Encounter);
            assert!(episode.is_active());
        }
        assert_ne!(
            adapter.identities["patient-1"].episode_id,
            adapter.identities["patient-2"].episode_id
        );
    }

    #[test]
    fn duplicate_or_invalid_legacy_ids_are_rejected_before_registry_creation() {
        assert!(matches!(
            EdIdentityAdapter::from_legacy_patient_ids(["same", "same"]),
            Err(IdentityError::InvalidIdentifier(
                "duplicate_legacy_ed_patient_id"
            ))
        ));
        assert!(matches!(
            EdIdentityAdapter::from_legacy_patient_ids([" patient"]),
            Err(IdentityError::InvalidIdentifier("legacy_ed_patient_id"))
        ));
    }

    #[test]
    fn closing_an_ed_encounter_does_not_exit_the_person() {
        let mut adapter = EdIdentityAdapter::from_legacy_patient_ids(["patient-1"]).unwrap();
        let identity = adapter.identities["patient-1"].clone();
        adapter.close_encounter("patient-1").unwrap();
        assert!(
            !adapter
                .registry
                .episode(&identity.episode_id)
                .unwrap()
                .is_active()
        );
        assert!(adapter.registry.person(&identity.person_id).is_some());
    }
}
