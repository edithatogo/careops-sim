use careops_ed::{parse_scenario_json, run_scenario, PatientStatus};

#[test]
fn v1_identity_adapter_fixtures_keep_their_legacy_patient_ids_in_run_results() {
    for source in [
        include_str!("../examples/nominal_mvp.json"),
        include_str!("../examples/constrained_mvp.json"),
        include_str!("../examples/surge_mvp.json"),
        include_str!("../examples/one_patient.json"),
    ] {
        let scenario = parse_scenario_json(source).unwrap();
        let summary = run_scenario(&scenario).unwrap();
        let input_ids: std::collections::BTreeSet<_> = scenario
            .patients
            .iter()
            .map(|patient| patient.patient_id.as_str())
            .collect();
        let output_ids: std::collections::BTreeSet<_> = summary
            .patients
            .iter()
            .map(|patient| patient.patient_id.as_str())
            .collect();
        assert_eq!(output_ids, input_ids);
        assert_eq!(summary.arrivals, scenario.patients.len());
        assert_eq!(summary.completed + summary.unfinished, summary.arrivals);
        assert_eq!(
            summary
                .patients
                .iter()
                .filter(|patient| patient.status == PatientStatus::Completed)
                .count(),
            summary.completed
        );
        assert_eq!(
            summary
                .patients
                .iter()
                .filter(|patient| patient.status == PatientStatus::Unfinished)
                .count(),
            summary.unfinished
        );
    }
}
