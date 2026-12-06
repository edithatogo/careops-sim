//! Reference oracles for ED batch estimands and native-v2 captured traces.

#[cfg(feature = "native-data")]
use careops_ed::disposition::batch_runner::{
    allocate_replication_seeds, run_batch_with_workers, BatchConfig,
};
use careops_ed::disposition::batch_runner::{compute_batch_aggregates, ReplicationResult};
#[cfg(feature = "native-data")]
use careops_ed::disposition::native_output::{
    export_native_batch, read_native_dataset, ExportLimits, NativeFormat,
};
#[cfg(feature = "native-data")]
use careops_ed::{parse_scenario_json, run_scenario, PatientStatus};
#[cfg(feature = "native-data")]
use std::collections::BTreeSet;

#[test]
fn batch_aggregates_use_equal_replication_means_sample_se_and_pooled_completion() {
    let results = [
        ReplicationResult {
            replication_index: 0,
            seed: 11,
            arrivals: 100,
            started: 95,
            completed: 80,
            unfinished: 20,
            mean_wait_ticks: 10.0,
            horizon_ticks: 100,
        },
        ReplicationResult {
            replication_index: 1,
            seed: 12,
            arrivals: 10,
            started: 8,
            completed: 5,
            unfinished: 5,
            mean_wait_ticks: 4.0,
            horizon_ticks: 100,
        },
    ];

    let (mean_wait, standard_error, completion_rate) =
        compute_batch_aggregates(&results).expect("valid replication summaries");

    // Mean of replication means: (10 + 4) / 2, not patient-weighted (9.45...).
    assert_eq!(mean_wait, 7.0);
    // Sample variance of [10, 4] is 18; SE = sqrt(18 / 2) = 3.
    assert_eq!(standard_error, 3.0);
    // Completion is pooled across arrivals: (80 + 5) / (100 + 10).
    assert!((completion_rate - 85.0 / 110.0).abs() < 1e-15);
}

#[test]
#[cfg(feature = "native-data")]
fn exported_patient_rows_match_seeded_single_replication_reference_traces() {
    let scenario = parse_scenario_json(include_str!("../examples/one_patient.json"))
        .expect("parse deterministic one-patient fixture");
    let config = BatchConfig {
        batch_id: "r10-reference".to_string(),
        scenario_id: scenario.scenario_id.clone(),
        base_seed: scenario.seed,
        replications: 3,
        num_workers: 1,
        horizon_override: None,
        checkpoint_interval: None,
        ..BatchConfig::default()
    };

    // Build the independent oracle before running and capturing the batch.
    let seeds = allocate_replication_seeds(config.base_seed, config.replications);
    let references: Vec<_> = seeds
        .iter()
        .map(|seed| {
            let mut input = scenario.clone();
            input.seed = *seed;
            run_scenario(&input).expect("run independent seeded reference")
        })
        .collect();

    let batch =
        run_batch_with_workers(&scenario, &config, None, None, None).expect("run reference batch");
    let destination = tempfile::tempdir().expect("create synthetic output directory");
    let manifest = export_native_batch(
        &scenario,
        &batch,
        destination.path(),
        NativeFormat::Parquet,
        ExportLimits::default(),
    )
    .expect("export original capture");
    assert_eq!(
        manifest
            .tables
            .iter()
            .map(|table| table.name.as_str())
            .collect::<Vec<_>>(),
        ["patients", "replications", "metrics"]
    );
    let dataset = read_native_dataset(destination.path()).expect("read native output");
    let patients = dataset.patients();
    assert_eq!(patients.height(), references.len());
    let mut seen = BTreeSet::new();
    for row in 0..patients.height() {
        let index = patients
            .column("replication_index")
            .unwrap()
            .u64()
            .unwrap()
            .get(row)
            .unwrap();
        let index = usize::try_from(index).expect("replication index fits usize");
        assert!(seen.insert(index), "duplicate replication row");
        let reference = references.get(index).expect("known replication");
        assert_eq!(reference.patients.len(), 1);
        let patient = &reference.patients[0];
        assert_eq!(
            patients
                .column("patient_id")
                .unwrap()
                .str()
                .unwrap()
                .get(row),
            Some(patient.patient_id.as_str())
        );
        assert_eq!(
            patients.column("seed").unwrap().u64().unwrap().get(row),
            Some(seeds[index])
        );
        assert_eq!(
            patients
                .column("resource_id")
                .unwrap()
                .str()
                .unwrap()
                .get(row),
            Some(scenario.patients[0].resource_id.as_str())
        );
        let status = match patient.status {
            PatientStatus::Completed => "completed",
            PatientStatus::Unfinished => "unfinished",
        };
        assert_eq!(
            patients.column("status").unwrap().str().unwrap().get(row),
            Some(status)
        );
        for (name, expected) in [
            ("arrival_tick", Some(patient.arrival_tick)),
            ("start_tick", patient.start_tick),
            ("completion_tick", patient.completion_tick),
            ("work_ticks", Some(patient.work_ticks)),
            ("wait_ticks", patient.wait_ticks),
            ("elapsed_ticks", patient.elapsed_ticks),
        ] {
            assert_eq!(
                patients
                    .column(&format!("{name}_hi"))
                    .unwrap()
                    .u64()
                    .unwrap()
                    .get(row),
                expected.map(|_| 0),
                "{name} high limb"
            );
            assert_eq!(
                patients
                    .column(&format!("{name}_lo"))
                    .unwrap()
                    .u64()
                    .unwrap()
                    .get(row),
                expected,
                "{name} low limb"
            );
        }
    }
    assert_eq!(seen, (0..references.len()).collect());
}
