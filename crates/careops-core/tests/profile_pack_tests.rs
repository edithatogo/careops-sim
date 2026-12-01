use careops_core::{JurisdictionProfile, SiteProfile};
use std::path::PathBuf;

#[test]
fn test_load_real_jurisdiction_profiles() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../profiles/jurisdictions");
    let qld_path = root.join("qld_health_v1.json");
    assert!(qld_path.exists(), "qld_health_v1.json must exist");

    let profile = JurisdictionProfile::load_from_file(&qld_path).expect("load qld_health_v1.json");
    assert_eq!(profile.jurisdiction_id, "qld_health");
    assert!(profile.transport_fleet.len() >= 5);
    assert!(profile.clinical_roles.len() >= 10);

    let ats1 = profile
        .get_priority(&careops_core::DomainPriorityCategory::Emergency, "ATS1")
        .expect("ATS1 priority record");
    assert_eq!(ats1.preemption_tier, 5);
    assert_eq!(ats1.target_window_ticks, 0);

    let cat1 = profile
        .get_priority(&careops_core::DomainPriorityCategory::AcuteTheatre, "Cat1")
        .expect("Cat1 acute theatre record");
    assert_eq!(cat1.preemption_tier, 5);
    assert_eq!(cat1.target_window_ticks, 1800);
}

#[test]
fn test_load_real_site_profiles() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../profiles/sites");
    let cairns_path = root.join("cairns_hospital_v1.json");
    assert!(cairns_path.exists(), "cairns_hospital_v1.json must exist");

    let site = SiteProfile::load_from_file(&cairns_path).expect("load cairns_hospital_v1.json");
    assert_eq!(site.site_id, "cairns_hospital");
    assert_eq!(site.jurisdiction_id, "qld_health");
    assert!(!site.spaces.is_empty());
    assert!(!site.staffing_pools.is_empty());
    assert!(!site.egress_destinations.is_empty());

    let regional_path = root.join("generic_regional_hospital_v1.json");
    let regional_site = SiteProfile::load_from_file(&regional_path)
        .expect("load generic_regional_hospital_v1.json");
    assert_eq!(regional_site.site_id, "generic_regional_hospital");
}
