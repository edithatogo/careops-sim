use std::collections::BTreeMap;

use careops_core::pathway::{self, StageGraph, StageNode};
use careops_core::profile;
use careops_core::{
    CapabilitySet, DomainPriorityCategory, JurisdictionProfile, PathwayGraph, PriorityRecord,
    ProcedureSpec, SiteProfile, StaffRequirement, StaffRosterPool, StageDefinition, StageId,
    TeamRole, TransitionRule,
};

#[test]
fn graph_interfaces_share_the_same_stage_identifier() {
    let stage_id: StageId = "synthetic-stage".into();
    let mut legacy = PathwayGraph::new();
    legacy.add_stage(StageDefinition::new(
        stage_id.clone(),
        "Synthetic stage",
        CapabilitySet::new(),
        None,
        5,
        TransitionRule::Complete {
            egress_destination: "synthetic-exit".into(),
        },
    ));
    legacy.set_initial_stage(stage_id.clone());
    assert!(legacy.validate().is_ok());

    let mut configured = StageGraph::new();
    configured.add_node(StageNode {
        id: stage_id.clone(),
        name: "Synthetic stage".into(),
        max_repetitions: 1,
        is_terminal: true,
    });
    assert!(configured.is_terminal(&stage_id).unwrap());
    let graph_stage: pathway::graph::StageId = stage_id;
    assert!(legacy.get_stage(&graph_stage).is_some());
}

#[test]
fn profile_pack_and_layered_profile_apis_remain_distinct() {
    let mut schemes = BTreeMap::new();
    schemes.insert(
        DomainPriorityCategory::Emergency,
        vec![PriorityRecord::new(
            "synthetic-priority",
            DomainPriorityCategory::Emergency,
            "Synthetic",
            1,
            2,
            1.0,
        )],
    );
    let pack = JurisdictionProfile {
        jurisdiction_id: "synthetic-jurisdiction".into(),
        name: "Synthetic".into(),
        version: "1".into(),
        priority_schemes: schemes,
        transport_fleet: vec![],
        clinical_roles: vec![],
    };
    let encoded = serde_json::to_string(&pack).unwrap();
    let decoded: profile::pack::JurisdictionProfile = serde_json::from_str(&encoded).unwrap();
    assert!(decoded
        .get_priority(&DomainPriorityCategory::Emergency, "synthetic-priority")
        .is_some());

    let site = SiteProfile {
        site_id: "synthetic-site".into(),
        name: "Synthetic".into(),
        jurisdiction_id: "synthetic-jurisdiction".into(),
        version: "1".into(),
        spaces: vec![],
        staffing_pools: BTreeMap::new(),
        egress_destinations: vec![],
    };
    let encoded = serde_json::to_string(&site).unwrap();
    let decoded: profile::pack::SiteProfile = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.site_id, "synthetic-site");

    let layered_jurisdiction = profile::JurisdictionProfile::default();
    let layered_site = profile::SiteProfile::default_regional_hospital("synthetic-jurisdiction");
    assert_eq!(layered_jurisdiction.schema_version, 1);
    assert_eq!(layered_site.jurisdiction_id, "synthetic-jurisdiction");
}

#[test]
fn repeated_roster_roles_cannot_overallocate_or_mutate_on_failure() {
    let mut pool = StaffRosterPool::new();
    pool.set_capacity("synthetic-role", 1);
    let procedure = ProcedureSpec::new(
        "synthetic-procedure",
        "Synthetic",
        1,
        vec![
            StaffRequirement::new("synthetic-role", 1),
            StaffRequirement::new("synthetic-role", 1),
        ],
    );
    assert!(!pool.can_allocate_procedure(&procedure));
    assert!(!pool.allocate_procedure(&procedure));
    assert_eq!(pool.available(&TeamRole("synthetic-role".into())), 1);
}

#[test]
fn repeated_roster_roles_allocate_and_release_as_one_request() {
    let mut pool = StaffRosterPool::new();
    pool.set_capacity("synthetic-role", 2);
    let procedure = ProcedureSpec::new(
        "synthetic-procedure",
        "Synthetic",
        1,
        vec![
            StaffRequirement::new("synthetic-role", 1),
            StaffRequirement::new("synthetic-role", 1),
        ],
    );
    assert!(pool.allocate_procedure(&procedure));
    assert_eq!(pool.available(&TeamRole("synthetic-role".into())), 0);
    pool.release_procedure(&procedure);
    assert_eq!(pool.available(&TeamRole("synthetic-role".into())), 2);
}

#[test]
fn overflowing_roster_requirements_fail_without_mutating_capacity() {
    let mut pool = StaffRosterPool::new();
    pool.set_capacity("synthetic-role", u32::MAX);
    let procedure = ProcedureSpec::new(
        "synthetic-procedure",
        "Synthetic",
        1,
        vec![
            StaffRequirement::new("synthetic-role", u32::MAX),
            StaffRequirement::new("synthetic-role", 1),
        ],
    );
    assert!(!pool.allocate_procedure(&procedure));
    assert_eq!(pool.available(&TeamRole("synthetic-role".into())), u32::MAX);
}
