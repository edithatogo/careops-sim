//! CareOps Core: Reusable discrete-event simulation, healthcare composition contracts,
//! and experiment lifecycle abstractions.

pub mod allocation;
pub mod birth;
pub mod boundary;
pub mod capacity;
pub mod egress;
pub mod entity;
pub mod experiment;
pub mod identity;
#[path = "pathway/mod.rs"]
pub mod pathway;
pub mod priority;
#[path = "profile/mod.rs"]
pub mod profile;
pub mod registry;
pub mod space;
pub mod staffing;
mod staffing_legacy;
pub mod transfer;
pub mod ward_community;

// Keep the original crate-root entry points alongside the newer domain modules.
pub use egress::{
    CrewStream, DirectEgressSink, EgressOutcome, EgressSink, HandoverPayload, TransportModality,
};
pub use entity::{EntitySpawningRelationship, LinkedEntityPair, NeonatalBirthRecord};
pub use pathway::{PathwayGraph, StageDefinition, StageEpisodeRecord, StageId, TransitionRule};
pub use priority::{DomainPriorityCategory, PriorityRecord};
pub use profile::pack::{JurisdictionProfile, SiteProfile};
pub use space::{CapabilitySet, EquipmentCapability, SpaceCapability, SpaceProfile, SpaceRegistry};
pub use staffing::{ProcedureSpec, StaffRequirement, StaffRosterPool, TeamRole};
