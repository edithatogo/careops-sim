use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use careops_core::experiment::allocate_replication_seeds;
use careops_core::pathway::PathwayRngStreams;
use careops_core::transfer::{
    ApplyOutcome, EpisodeId, MessageId, PersonId, ServiceId, TransferCommand, TransferEnvelope,
    TransferManager, TransferOperationId, TransferRequest, TransferState,
};
use careops_ed::disposition::api_runner::{CancellationToken, ExitCodeDef};
use careops_ed::disposition::batch_runner::{
    resume_batch_from_checkpoint, run_batch_with_workers, BatchConfig, BatchProgress,
};
use careops_ed::{parse_scenario_json, run_scenario, ScenarioConfig};

struct TestTempDir(PathBuf);

impl TestTempDir {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "careops-a6-3-recovery-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestTempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn nominal_scenario() -> ScenarioConfig {
    parse_scenario_json(include_str!("../examples/nominal_mvp.json")).unwrap()
}

fn batch_config(batch_id: &str, workers: usize, checkpoint_interval: Option<usize>) -> BatchConfig {
    BatchConfig {
        batch_id: batch_id.into(),
        scenario_id: "nominal-mvp-a6-3".into(),
        base_seed: 0xA6_03_2026,
        replications: 4,
        num_workers: workers,
        horizon_override: Some(200),
        checkpoint_interval,
        ..BatchConfig::default()
    }
}

fn unrelated_core_activity(seed: u64) -> Vec<u64> {
    let seeds = allocate_replication_seeds(seed, 8);
    assert_eq!(seeds.len(), 8);

    let mut transfers = TransferManager::default();
    let operation = TransferOperationId::new(1);
    assert_eq!(
        transfers
            .apply(TransferEnvelope::new(
                operation,
                MessageId::new(1),
                0,
                0,
                TransferCommand::Request {
                    request: TransferRequest {
                        person_id: PersonId::new(1),
                        episode_id: EpisodeId::new(1),
                        origin_service: ServiceId::new(1),
                        destination_service: ServiceId::new(2),
                        request_expires_at: None,
                        origin_resources: vec![],
                    },
                },
            ))
            .unwrap(),
        ApplyOutcome::Applied
    );
    assert_eq!(
        transfers.snapshot(operation).unwrap().state,
        TransferState::Requested
    );
    assert_eq!(
        transfers
            .apply(TransferEnvelope::new(
                operation,
                MessageId::new(2),
                1,
                1,
                TransferCommand::Offer { expires_at: None },
            ))
            .unwrap(),
        ApplyOutcome::Applied
    );
    assert_eq!(
        transfers.snapshot(operation).unwrap().state,
        TransferState::Offered
    );

    let mut streams = PathwayRngStreams::new(seed);
    for _ in 0..128 {
        streams.service_stream.next_uniform();
        streams.routing_stream.next_uniform();
    }
    assert_eq!(streams.progression_stream.draw_count, 0);
    seeds
}

#[test]
fn ed_replications_conserve_work_and_recover_identically_across_workers() {
    let scenario = nominal_scenario();

    // Independent Core stream and experiment activity cannot mutate a repeated
    // same-seed ED run through hidden process-global state.
    let before_unrelated = run_scenario(&scenario).unwrap();
    let expected_unrelated_seeds = allocate_replication_seeds(scenario.seed, 8);
    let actual_unrelated_seeds = unrelated_core_activity(scenario.seed);
    assert_eq!(expected_unrelated_seeds, actual_unrelated_seeds);
    let after_unrelated = run_scenario(&scenario).unwrap();
    assert_eq!(before_unrelated, after_unrelated);

    // Service/routing draws have their own namespaces and leave progression
    // draws exactly where they were before that module activity.
    let mut baseline_streams = PathwayRngStreams::new(424_242);
    let mut interleaved_streams = PathwayRngStreams::new(424_242);
    let expected_progression: Vec<_> = (0..10)
        .map(|_| baseline_streams.progression_stream.next_exponential(0.05))
        .collect();
    for _ in 0..100 {
        interleaved_streams.service_stream.next_uniform();
        interleaved_streams.routing_stream.next_uniform();
    }
    let actual_progression: Vec<_> = (0..10)
        .map(|_| {
            interleaved_streams
                .progression_stream
                .next_exponential(0.05)
        })
        .collect();
    assert_eq!(expected_progression, actual_progression);

    let one_worker = run_batch_with_workers(
        &scenario,
        &batch_config("a6-3-one-worker", 1, None),
        None,
        None,
        None,
    )
    .unwrap();
    let two_workers = run_batch_with_workers(
        &scenario,
        &batch_config("a6-3-two-workers", 2, None),
        None,
        None,
        None,
    )
    .unwrap();
    let four_workers = run_batch_with_workers(
        &scenario,
        &batch_config("a6-3-four-workers", 4, None),
        None,
        None,
        None,
    )
    .unwrap();
    let expected_batch_seeds = allocate_replication_seeds(0xA6_03_2026, 4);

    for result in [&one_worker, &two_workers, &four_workers] {
        assert_eq!(result.replications.len(), 4);
        for (expected_index, replication) in result.replications.iter().enumerate() {
            assert_eq!(replication.replication_index, expected_index);
            assert_eq!(replication.seed, expected_batch_seeds[expected_index]);
            assert_eq!(
                replication.arrivals,
                replication.completed + replication.unfinished
            );
            assert!(replication.started <= replication.arrivals);
        }
    }
    assert_eq!(one_worker.replications, two_workers.replications);
    assert_eq!(one_worker.replications, four_workers.replications);
    assert_eq!(
        one_worker.aggregate_mean_wait,
        two_workers.aggregate_mean_wait
    );
    assert_eq!(
        one_worker.aggregate_mean_wait,
        four_workers.aggregate_mean_wait
    );
    assert_eq!(
        one_worker.aggregate_std_error,
        two_workers.aggregate_std_error
    );
    assert_eq!(
        one_worker.aggregate_std_error,
        four_workers.aggregate_std_error
    );
    assert_eq!(
        one_worker.mean_completion_rate,
        two_workers.mean_completion_rate
    );
    assert_eq!(
        one_worker.mean_completion_rate,
        four_workers.mean_completion_rate
    );

    // Interrupt an actual run after its first completed replication. The runner
    // must checkpoint completed work, publish only a partial marker, and resume
    // the pending replications to the exact uninterrupted baseline.
    let baseline = run_batch_with_workers(
        &scenario,
        &batch_config("a6-3-recovery", 2, None),
        None,
        None,
        None,
    )
    .unwrap();
    let output_dir = TestTempDir::new();
    let token = CancellationToken::new();
    let cancel_after_first = token.clone();
    let callback = move |progress: BatchProgress| {
        if progress.completed_replications == 1 {
            cancel_after_first.cancel();
        }
    };
    let interrupted = run_batch_with_workers(
        &scenario,
        &batch_config("a6-3-recovery", 1, Some(1)),
        Some(output_dir.path()),
        Some(&token),
        Some(&callback),
    );
    assert_eq!(interrupted.unwrap_err().code, ExitCodeDef::Interrupted);

    let checkpoint_path = output_dir.path().join(if cfg!(feature = "native-data") {
        "capture/checkpoint.json"
    } else {
        "checkpoint.json"
    });
    let partial_path = output_dir.path().join("batch_run.partial");
    let final_path = output_dir.path().join("batch_run.json");
    assert!(checkpoint_path.exists());
    assert!(partial_path.exists());
    assert!(!final_path.exists());
    let checkpoint_bytes = fs::read(&checkpoint_path).unwrap();
    #[cfg(feature = "native-data")]
    let checkpoint: careops_ed::capture::CaptureCheckpoint =
        serde_json::from_slice(&checkpoint_bytes).unwrap();
    #[cfg(not(feature = "native-data"))]
    let checkpoint: careops_ed::disposition::batch_runner::BatchCheckpoint =
        serde_json::from_slice(&checkpoint_bytes).unwrap();
    assert_eq!(checkpoint.completed_replications.len(), 1);
    assert_eq!(checkpoint.pending_indices.len(), 3);

    let resumed =
        resume_batch_from_checkpoint(&checkpoint_path, &scenario, 2, output_dir.path(), None)
            .unwrap();
    assert_eq!(resumed.status, "complete");
    assert_eq!(resumed.replications, baseline.replications);
    assert_eq!(resumed.aggregate_mean_wait, baseline.aggregate_mean_wait);
    assert_eq!(resumed.aggregate_std_error, baseline.aggregate_std_error);
    assert_eq!(resumed.mean_completion_rate, baseline.mean_completion_rate);
    assert!(final_path.exists());
    assert!(!partial_path.exists());
}
