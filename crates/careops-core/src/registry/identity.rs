//! Stable synthetic person/episode identities and typed relationship accounting.
//!
//! Runtime ECS handles are intentionally not used as longitudinal identifiers.

use serde::{de::Error as DeError, Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

pub const IDENTITY_SNAPSHOT_VERSION: u16 = 2;

macro_rules! identifier_type {
    ($name:ident, $label:literal) => {
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, IdentityError> {
                let value = value.into();
                if value.trim().is_empty() || value.trim() != value {
                    return Err(IdentityError::InvalidIdentifier($label));
                }
                Ok(Self(value))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                Self::new(String::deserialize(deserializer)?).map_err(D::Error::custom)
            }
        }
    };
}

identifier_type!(PersonId, "person_id");
identifier_type!(BirthMessageId, "birth_message_id");
identifier_type!(ServiceEpisodeId, "service_episode_id");
identifier_type!(ReferralId, "referral_id");
identifier_type!(EncounterId, "encounter_id");
identifier_type!(AdmissionId, "admission_id");
identifier_type!(TransferId, "transfer_id");

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PersonOrigin {
    Entry,
    Birth,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PersonLifecycle {
    Active,
    Exited,
    Deceased,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceEpisodeKind {
    Referral,
    Encounter,
    Admission,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ServiceEpisodeLifecycle {
    Active,
    Closed,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipKind {
    ParentOf,
    DependentOf,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BirthRoute {
    Vaginal,
    Operative,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PersonSeed {
    id: PersonId,
    stream_namespace: String,
}

impl PersonSeed {
    pub fn new(id: PersonId, stream_namespace: impl Into<String>) -> Result<Self, IdentityError> {
        let stream_namespace = stream_namespace.into();
        if stream_namespace.trim().is_empty() || stream_namespace.trim() != stream_namespace {
            return Err(IdentityError::InvalidIdentifier("person_stream_namespace"));
        }
        Ok(Self {
            id,
            stream_namespace,
        })
    }

    pub fn person_id(&self) -> &PersonId {
        &self.id
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PersonRecord {
    id: PersonId,
    origin: PersonOrigin,
    lifecycle: PersonLifecycle,
    stream_namespace: String,
}

impl PersonRecord {
    pub fn id(&self) -> &PersonId {
        &self.id
    }

    pub fn origin(&self) -> PersonOrigin {
        self.origin
    }

    pub fn lifecycle(&self) -> PersonLifecycle {
        self.lifecycle
    }

    pub fn stream_namespace(&self) -> &str {
        &self.stream_namespace
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceEpisodeRecord {
    id: ServiceEpisodeId,
    person_id: PersonId,
    kind: ServiceEpisodeKind,
    lifecycle: ServiceEpisodeLifecycle,
}

impl ServiceEpisodeRecord {
    pub fn id(&self) -> &ServiceEpisodeId {
        &self.id
    }

    pub fn person_id(&self) -> &PersonId {
        &self.person_id
    }

    pub fn kind(&self) -> ServiceEpisodeKind {
        self.kind
    }

    pub fn is_active(&self) -> bool {
        self.lifecycle == ServiceEpisodeLifecycle::Active
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Relationship {
    from: PersonId,
    to: PersonId,
    kind: RelationshipKind,
}

impl Relationship {
    pub fn from(&self) -> &PersonId {
        &self.from
    }

    pub fn to(&self) -> &PersonId {
        &self.to
    }

    pub fn kind(&self) -> RelationshipKind {
        self.kind
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BirthRecord {
    parent: PersonId,
    route: BirthRoute,
    infants: Vec<PersonId>,
    #[serde(default)]
    message_id: Option<BirthMessageId>,
}

impl BirthRecord {
    pub fn parent(&self) -> &PersonId {
        &self.parent
    }

    pub fn route(&self) -> BirthRoute {
        self.route
    }

    pub fn infants(&self) -> &[PersonId] {
        &self.infants
    }

    pub fn message_id(&self) -> Option<&BirthMessageId> {
        self.message_id.as_ref()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PopulationSummary {
    pub created: usize,
    pub active: usize,
    pub exited: usize,
    pub deceased: usize,
    pub entered: usize,
    pub born: usize,
    pub birth_batches: usize,
}

impl PopulationSummary {
    pub fn is_conserved(self) -> bool {
        self.created == self.active + self.exited + self.deceased
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IdentityError {
    InvalidIdentifier(&'static str),
    DuplicatePerson(PersonId),
    DuplicatePersonInBatch(PersonId),
    DuplicateBirthMessage(BirthMessageId),
    DuplicateEpisode(ServiceEpisodeId),
    DuplicateRelationship,
    EmptyBirth,
    ExistingPerson(PersonId),
    MissingPerson(PersonId),
    MissingEpisode(ServiceEpisodeId),
    PersonNotActive(PersonId),
    EpisodeNotActive(ServiceEpisodeId),
    SelfRelationship,
    RelationshipCycle,
    UnsupportedSnapshotVersion(u16),
    InvalidSnapshot(String),
    SnapshotCodec(String),
}

impl Display for IdentityError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "identity registry error: {self:?}")
    }
}

impl Error for IdentityError {}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct RegistryState {
    people: BTreeMap<PersonId, PersonRecord>,
    episodes: BTreeMap<ServiceEpisodeId, ServiceEpisodeRecord>,
    relationships: BTreeSet<Relationship>,
    births: Vec<BirthRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub struct PersonEpisodeRegistry {
    state: RegistryState,
}

/// Versioned portable snapshot; vectors preserve duplicate-key detection on restore.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IdentitySnapshot {
    schema_version: u16,
    people: Vec<PersonRecord>,
    episodes: Vec<ServiceEpisodeRecord>,
    relationships: Vec<Relationship>,
    births: Vec<BirthRecord>,
}

impl PersonEpisodeRegistry {
    pub fn enter_person(&mut self, seed: PersonSeed) -> Result<(), IdentityError> {
        self.insert_person(seed, PersonOrigin::Entry)
    }

    pub fn record_birth(
        &mut self,
        parent: PersonId,
        route: BirthRoute,
        infants: Vec<PersonSeed>,
    ) -> Result<(), IdentityError> {
        self.record_birth_with_message(None, parent, route, infants)
    }

    pub fn record_birth_message(
        &mut self,
        message_id: BirthMessageId,
        parent: PersonId,
        route: BirthRoute,
        infants: Vec<PersonSeed>,
    ) -> Result<(), IdentityError> {
        if self
            .state
            .births
            .iter()
            .any(|birth| birth.message_id.as_ref() == Some(&message_id))
        {
            return Err(IdentityError::DuplicateBirthMessage(message_id));
        }
        self.record_birth_with_message(Some(message_id), parent, route, infants)
    }

    fn record_birth_with_message(
        &mut self,
        message_id: Option<BirthMessageId>,
        parent: PersonId,
        route: BirthRoute,
        infants: Vec<PersonSeed>,
    ) -> Result<(), IdentityError> {
        if !self.state.people.contains_key(&parent) {
            return Err(IdentityError::MissingPerson(parent));
        }
        if infants.is_empty() {
            return Err(IdentityError::EmptyBirth);
        }

        let mut new_ids = BTreeSet::new();
        for infant in &infants {
            if self.state.people.contains_key(&infant.id) {
                return Err(IdentityError::ExistingPerson(infant.id.clone()));
            }
            if !new_ids.insert(infant.id.clone()) {
                return Err(IdentityError::DuplicatePersonInBatch(infant.id.clone()));
            }
            validate_stream_namespace(&infant.stream_namespace)?;
        }

        let ids = infants
            .iter()
            .map(|seed| seed.id.clone())
            .collect::<Vec<_>>();
        for seed in infants {
            self.insert_person(seed, PersonOrigin::Birth)?;
        }
        for infant in &ids {
            self.state.relationships.insert(Relationship {
                from: parent.clone(),
                to: infant.clone(),
                kind: RelationshipKind::ParentOf,
            });
        }
        self.state.births.push(BirthRecord {
            parent,
            route,
            infants: ids,
            message_id,
        });
        Ok(())
    }

    pub fn open_episode(
        &mut self,
        id: ServiceEpisodeId,
        person_id: PersonId,
        kind: ServiceEpisodeKind,
    ) -> Result<(), IdentityError> {
        let person = self
            .state
            .people
            .get(&person_id)
            .ok_or_else(|| IdentityError::MissingPerson(person_id.clone()))?;
        if person.lifecycle != PersonLifecycle::Active {
            return Err(IdentityError::PersonNotActive(person_id));
        }
        if self.state.episodes.contains_key(&id) {
            return Err(IdentityError::DuplicateEpisode(id));
        }
        self.state.episodes.insert(
            id.clone(),
            ServiceEpisodeRecord {
                id,
                person_id,
                kind,
                lifecycle: ServiceEpisodeLifecycle::Active,
            },
        );
        Ok(())
    }

    pub fn close_episode(&mut self, id: &ServiceEpisodeId) -> Result<(), IdentityError> {
        let episode = self
            .state
            .episodes
            .get_mut(id)
            .ok_or_else(|| IdentityError::MissingEpisode(id.clone()))?;
        if episode.lifecycle != ServiceEpisodeLifecycle::Active {
            return Err(IdentityError::EpisodeNotActive(id.clone()));
        }
        episode.lifecycle = ServiceEpisodeLifecycle::Closed;
        Ok(())
    }

    pub fn add_relationship(
        &mut self,
        from: PersonId,
        to: PersonId,
        kind: RelationshipKind,
    ) -> Result<(), IdentityError> {
        if !self.state.people.contains_key(&from) {
            return Err(IdentityError::MissingPerson(from));
        }
        if !self.state.people.contains_key(&to) {
            return Err(IdentityError::MissingPerson(to));
        }
        if from == to {
            return Err(IdentityError::SelfRelationship);
        }
        let relationship = Relationship { from, to, kind };
        if self.state.relationships.contains(&relationship) {
            return Err(IdentityError::DuplicateRelationship);
        }
        if self.reachable(&relationship.to, &relationship.from) {
            return Err(IdentityError::RelationshipCycle);
        }
        self.state.relationships.insert(relationship);
        Ok(())
    }

    pub fn unlink_relationship(
        &mut self,
        from: &PersonId,
        to: &PersonId,
        kind: RelationshipKind,
    ) -> bool {
        self.state.relationships.remove(&Relationship {
            from: from.clone(),
            to: to.clone(),
            kind,
        })
    }

    pub fn exit_person(&mut self, id: &PersonId) -> Result<(), IdentityError> {
        self.transition_person(id, PersonLifecycle::Exited)
    }

    pub fn mark_deceased(&mut self, id: &PersonId) -> Result<(), IdentityError> {
        self.transition_person(id, PersonLifecycle::Deceased)
    }

    pub fn person(&self, id: &PersonId) -> Option<&PersonRecord> {
        self.state.people.get(id)
    }

    pub fn episode(&self, id: &ServiceEpisodeId) -> Option<&ServiceEpisodeRecord> {
        self.state.episodes.get(id)
    }

    pub fn episodes_for(&self, person_id: &PersonId) -> Vec<&ServiceEpisodeRecord> {
        self.state
            .episodes
            .values()
            .filter(|episode| &episode.person_id == person_id)
            .collect()
    }

    pub fn relationships(&self) -> impl Iterator<Item = &Relationship> {
        self.state.relationships.iter()
    }

    pub fn births(&self) -> impl Iterator<Item = &BirthRecord> {
        self.state.births.iter()
    }

    pub fn population_summary(&self) -> PopulationSummary {
        let mut summary = PopulationSummary {
            created: self.state.people.len(),
            birth_batches: self.state.births.len(),
            ..PopulationSummary::default()
        };
        for person in self.state.people.values() {
            match person.origin {
                PersonOrigin::Entry => summary.entered += 1,
                PersonOrigin::Birth => summary.born += 1,
            }
            match person.lifecycle {
                PersonLifecycle::Active => summary.active += 1,
                PersonLifecycle::Exited => summary.exited += 1,
                PersonLifecycle::Deceased => summary.deceased += 1,
            }
        }
        summary
    }

    pub fn snapshot(&self) -> IdentitySnapshot {
        IdentitySnapshot {
            schema_version: IDENTITY_SNAPSHOT_VERSION,
            people: self.state.people.values().cloned().collect(),
            episodes: self.state.episodes.values().cloned().collect(),
            relationships: self.state.relationships.iter().cloned().collect(),
            births: self.state.births.clone(),
        }
    }

    pub fn restore(snapshot: IdentitySnapshot) -> Result<Self, IdentityError> {
        if !matches!(snapshot.schema_version, 1 | IDENTITY_SNAPSHOT_VERSION) {
            return Err(IdentityError::UnsupportedSnapshotVersion(
                snapshot.schema_version,
            ));
        }
        let mut registry = Self::default();
        for person in snapshot.people {
            validate_stream_namespace(&person.stream_namespace)
                .map_err(|error| IdentityError::InvalidSnapshot(error.to_string()))?;
            let id = person.id.clone();
            if registry.state.people.insert(id.clone(), person).is_some() {
                return Err(IdentityError::InvalidSnapshot(format!(
                    "duplicate person ID {}",
                    id.as_str()
                )));
            }
        }
        for episode in snapshot.episodes {
            if !registry.state.people.contains_key(&episode.person_id) {
                return Err(IdentityError::InvalidSnapshot(format!(
                    "episode {} refers to missing person {}",
                    episode.id.as_str(),
                    episode.person_id.as_str()
                )));
            }
            let id = episode.id.clone();
            if registry
                .state
                .episodes
                .insert(id.clone(), episode)
                .is_some()
            {
                return Err(IdentityError::InvalidSnapshot(format!(
                    "duplicate episode ID {}",
                    id.as_str()
                )));
            }
        }
        for relationship in snapshot.relationships {
            registry
                .add_relationship(
                    relationship.from.clone(),
                    relationship.to.clone(),
                    relationship.kind,
                )
                .map_err(|error| IdentityError::InvalidSnapshot(error.to_string()))?;
        }
        let mut born_ids = BTreeSet::new();
        let mut birth_message_ids = BTreeSet::new();
        for birth in snapshot.births {
            if let Some(message_id) = &birth.message_id {
                if !birth_message_ids.insert(message_id.clone()) {
                    return Err(IdentityError::InvalidSnapshot(
                        "duplicate birth message ID".to_owned(),
                    ));
                }
            }
            if !registry.state.people.contains_key(&birth.parent) || birth.infants.is_empty() {
                return Err(IdentityError::InvalidSnapshot(
                    "birth record has missing parent or no infants".to_owned(),
                ));
            }
            let mut batch_ids = BTreeSet::new();
            for infant in &birth.infants {
                let Some(record) = registry.state.people.get(infant) else {
                    return Err(IdentityError::InvalidSnapshot(format!(
                        "birth refers to missing person {}",
                        infant.as_str()
                    )));
                };
                if record.origin != PersonOrigin::Birth || !batch_ids.insert(infant.clone()) {
                    return Err(IdentityError::InvalidSnapshot(
                        "birth contains duplicate or non-birth person".to_owned(),
                    ));
                }
                if !born_ids.insert(infant.clone()) {
                    return Err(IdentityError::InvalidSnapshot(
                        "person occurs in more than one birth record".to_owned(),
                    ));
                }
            }
            // Birth records are historical accounting; a later explicit unlink
            // may remove the live parent relationship without erasing the birth.
            registry.state.births.push(birth);
        }
        let recorded_birth_people = registry
            .state
            .people
            .values()
            .filter(|person| person.origin == PersonOrigin::Birth)
            .count();
        if born_ids.len() != recorded_birth_people {
            return Err(IdentityError::InvalidSnapshot(
                "birth origin count does not match birth records".to_owned(),
            ));
        }
        let summary = registry.population_summary();
        if !summary.is_conserved() || summary.created != summary.entered + summary.born {
            return Err(IdentityError::InvalidSnapshot(
                "population accounting is not conserved".to_owned(),
            ));
        }
        Ok(registry)
    }

    pub fn to_json(&self) -> Result<String, IdentityError> {
        serde_json::to_string(&self.snapshot())
            .map_err(|error| IdentityError::SnapshotCodec(error.to_string()))
    }

    pub fn from_json(source: &str) -> Result<Self, IdentityError> {
        let snapshot: IdentitySnapshot = serde_json::from_str(source)
            .map_err(|error| IdentityError::SnapshotCodec(error.to_string()))?;
        Self::restore(snapshot)
    }

    fn insert_person(
        &mut self,
        seed: PersonSeed,
        origin: PersonOrigin,
    ) -> Result<(), IdentityError> {
        validate_stream_namespace(&seed.stream_namespace)?;
        if self.state.people.contains_key(&seed.id) {
            return Err(IdentityError::DuplicatePerson(seed.id));
        }
        let record = PersonRecord {
            id: seed.id.clone(),
            origin,
            lifecycle: PersonLifecycle::Active,
            stream_namespace: seed.stream_namespace,
        };
        self.state.people.insert(seed.id, record);
        Ok(())
    }

    fn transition_person(
        &mut self,
        id: &PersonId,
        next: PersonLifecycle,
    ) -> Result<(), IdentityError> {
        let person = self
            .state
            .people
            .get_mut(id)
            .ok_or_else(|| IdentityError::MissingPerson(id.clone()))?;
        if person.lifecycle != PersonLifecycle::Active {
            return Err(IdentityError::PersonNotActive(id.clone()));
        }
        person.lifecycle = next;
        Ok(())
    }

    fn reachable(&self, start: &PersonId, target: &PersonId) -> bool {
        let mut pending = vec![start.clone()];
        let mut seen = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if &current == target {
                return true;
            }
            if seen.insert(current.clone()) {
                pending.extend(
                    self.state
                        .relationships
                        .iter()
                        .filter(|edge| edge.from == current)
                        .map(|edge| edge.to.clone()),
                );
            }
        }
        false
    }
}

fn validate_stream_namespace(value: &str) -> Result<(), IdentityError> {
    if value.trim().is_empty() || value.trim() != value {
        return Err(IdentityError::InvalidIdentifier("person_stream_namespace"));
    }
    Ok(())
}
