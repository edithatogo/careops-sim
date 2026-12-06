# Phase B7 Evidence: Generic Birthing Suite Simulation Delivery — 2026-10-21

**Disposition: ACCEPTED** at the `careops-birthing` autonomous boundary.

This evidence artifact certifies the successful delivery and verification of the `careops-birthing` simulation crate and CLI runner (`careops-birthing-cli`), representing universal hospital birthing units with empirical AIHW/Queensland perinatal parameter intake, maternal labor progression, linked neonate spawning, capability-based spaces, 1:1 active midwifery staffing, Category 1 Emergency Caesarean escalation, and decoupled egress sink routing.

## 1. Domain Implementation Summary

1. **Parameter Calibration Intake (Phase B0)**:
   - Parameter pack: `model-inputs/birthing/parameters/aus_perinatal_baseline_v1.json`.
   - Validated against schema `model-inputs/birthing/schema/perinatal-parameters.schema.json`.
   - Incorporates empirical AIHW/Queensland Perinatal statistics:
     - Parity: 42% primiparous, 58% multiparous.
     - Mode: 53% spontaneous labor, 36% induction of labor, 11% elective planned caesarean.
     - Calibrated active first stage, second stage pushing, and third stage recovery durations.
     - Calibrated complication hazards: epidural (38%), augmentation (24%), Cat 1 emergency CS (3.5%), Cat 2 emergency CS (8.5%), instrumental (11%), PPH (7.5%), neonatal resuscitation (15%), SCN admission (12%).

2. **Labor Progression State Machine (Phase B1)**:
   - `LaborStage` enum: Antenatal Triage, Latent/Induction, Active First Stage, Second Stage Delivery, Third Stage Recovery, Acute Operative Delivery, DischargedOrTransferred.
   - Distinct physiological progression schedules conditioned on parity and interventions.

3. **Dynamic Neonatal Spawning & Dual-Patient Tracking (Phase B2)**:
   - Delivery event dynamically instantiates `NeonatePatient` linked to `MaternalPatient` via `careops_core::LinkedEntityPair`.
   - Dual-patient telemetry capturing correlated records: gestational age, birth weight, 1-min/5-min Apgar scores, resuscitation requirements, and SCN admission.

4. **Capability-Based Spaces & Cleaning Turnover (Phase B3)**:
   - Spaces configured with `CapabilitySet`: standard LDR suites, pool suites, continuous CTG stations, infant resuscitaires.
   - `BirthingSpaceTracker` modeling continuous labor occupancy, infection-control cleaning turnover (1,800s), and downstream boarding blocks.

5. **Midwifery & Medical Staffing Models (Phase B4)**:
   - Dedicated 1:1 midwifery care allocation throughout active labor (`ActiveFirstStage` and `SecondStageDelivery`).
   - `BirthingStaffCoordinator` enforcing staffing ratio invariants and shift handoff continuity.

6. **Acute Escalation & Preemption (Phase B5)**:
   - Category 1 Emergency Caesarean protocol with strict 30-minute decision-to-delivery target (`CAT1_DECISION_TO_DELIVERY_TARGET_TICKS = 1800`).
   - Preempts non-critical staffing and rapidly transfers to operating theatre egress sink.
   - Target breach tracking and delay duration accounting.

7. **Decoupled Egress Routing (Phase B6)**:
   - Mother and neonate dispatched to decoupled egress sinks: `PostnatalWardSink`, `OperatingTheatreSink`, `SpecialCareNurserySink`, and `RetrievalSink`.
   - Independent vs. joint routing: supports split egress (mother to Postnatal Ward, neonate to Special Care Nursery).

8. **CLI Runner & Telemetry (Phase B7)**:
   - `careops-birthing-cli` binary (`cargo run -p careops-birthing-cli`).
   - Scenario file `model-inputs/birthing/scenarios/nominal_birthing_suite_v1.json`.
   - Structured JSON telemetry export.

## 2. Verification Gate Results

1. **Unit & Integration Tests**:
   - `cargo test -p careops-birthing`: 6 unit tests, 3 integration tests (`birthing_integration_tests`), 100% pass rate.
   - `cargo test -p careops-birthing-cli`: Zero compilation errors, clean run.
   - `cargo test --workspace`: 100% pass rate across all 5 workspace crates (`careops-birthing`, `careops-birthing-cli`, `careops-core`, `careops-ed`, `careops-ed-cli`).

2. **Deterministic Replay Parity**:
   - Verified that seed-conditioned simulation runs produce identical patient trajectories, staffing allocations, delivery timestamps, and outcome summaries.
