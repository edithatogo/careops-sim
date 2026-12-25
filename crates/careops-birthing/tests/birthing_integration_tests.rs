use careops_birthing::{
    BirthingScenarioConfig, BirthingSimulationEngine, Parity, PerinatalParameters,
};
use careops_core::SiteProfile;
use std::path::PathBuf;

fn load_test_config(seed: u64, horizon_ticks: u64) -> BirthingScenarioConfig {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let site_path = manifest_dir.join("../../profiles/sites/cairns_hospital_v1.json");
    let params_path =
        manifest_dir.join("../../model-inputs/birthing/parameters/aus_perinatal_baseline_v1.json");

    let site = SiteProfile::load_from_file(site_path).expect("load site profile");
    let parameters = PerinatalParameters::load_from_file(params_path).expect("load parameters");

    BirthingScenarioConfig {
        scenario_id: "test_scenario".into(),
        name: "Test Birthing Suite Run".into(),
        horizon_ticks,
        seed,
        parameters,
        site,
    }
}

#[test]
fn test_birthing_suite_nominal_execution_and_neonate_spawning() {
    let config = load_test_config(42, 86400); // 24-hour horizon
    let mut engine = BirthingSimulationEngine::new(config);

    engine.admit_mother("mother_alpha", Parity::Multiparous);
    engine.admit_mother("mother_beta", Parity::Primiparous);

    let summary = engine.run_to_horizon();

    assert_eq!(summary.total_maternal_admissions, 2);
    // Multiparous mother delivers within 24 hours (10.8h first stage + 40m second stage + 20m third stage = ~12h)
    assert!(summary.total_births_delivered >= 1);
    assert_eq!(
        summary.total_births_delivered,
        summary.total_neonates_spawned
    );

    // Verify neonate records
    let births = engine.birth_records();
    assert!(!births.is_empty());
    assert_eq!(births[0].mother_id, "mother_alpha");
    assert!(births[0].birth_weight_grams > 2000);
}

#[test]
fn test_acute_cat1_caesarean_escalation_protocol() {
    let config = load_test_config(100, 7200);
    let mut engine = BirthingSimulationEngine::new(config);

    engine.admit_mother("mother_distress", Parity::Primiparous);

    // Step 15 minutes into admission
    engine.step(900);

    // Acute fetal distress triggers Category 1 Emergency Caesarean
    let escalation = engine
        .trigger_cat1_escalation("mother_distress")
        .expect("trigger cat1");
    assert_eq!(escalation.patient_id, "mother_distress");
    assert_eq!(escalation.target_window_ticks, 1800);
    assert!(escalation.delivery_tick.is_some());
    // In our engine, transfer (300s) + incision-to-delivery (900s) = 1,200s < 1,800s target
    assert!(!escalation.breached);

    let summary = engine.summary();
    assert_eq!(summary.total_emergency_cs_cat1, 1);
    assert_eq!(summary.total_theatre_transfers, 1);
    assert_eq!(summary.cat1_breaches, 0);
}

#[test]
fn test_deterministic_replay_parity() {
    let config1 = load_test_config(777, 43200);
    let mut engine1 = BirthingSimulationEngine::new(config1);
    engine1.admit_mother("mother_1", Parity::Primiparous);
    engine1.admit_mother("mother_2", Parity::Multiparous);
    let s1 = engine1.run_to_horizon().clone();

    let config2 = load_test_config(777, 43200);
    let mut engine2 = BirthingSimulationEngine::new(config2);
    engine2.admit_mother("mother_1", Parity::Primiparous);
    engine2.admit_mother("mother_2", Parity::Multiparous);
    let s2 = engine2.run_to_horizon().clone();

    assert_eq!(s1.total_maternal_admissions, s2.total_maternal_admissions);
    assert_eq!(s1.total_births_delivered, s2.total_births_delivered);
    assert_eq!(s1.total_neonates_spawned, s2.total_neonates_spawned);
    assert_eq!(s1.total_postnatal_transfers, s2.total_postnatal_transfers);
    assert_eq!(s1.peak_midwives_in_1to1_care, s2.peak_midwives_in_1to1_care);
}
