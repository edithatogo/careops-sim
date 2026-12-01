# Implementation Plan: Generic birthing suite simulation delivery

## B0 — Perinatal Evidence & Parameter Calibration Intake

- [x] B0.1 Compile AIHW and Queensland Perinatal parameter sets (parity, induction, labor duration distributions, intervention rates)
- [x] B0.2 Create structured JSON/YAML profile packs for baseline Australian Public Birthing Unit
- [x] B0.3 Validate evidence distributions and unit tests for parameter loaders
- [x] B0.4 Phase verification and checkpoint (Refer to workflow.md)

## B1 — Birthing Suite Episode Lifecycle & Labor Progression

- [x] B1.1 Implement `LaborStage` state machine (Antenatal Triage, Latent/Induction, Active First Stage, Second Stage Delivery, Third Stage Recovery)
- [x] B1.2 Model stochastic competing risks (progression, failure to progress, augmentation, fetal distress)
- [x] B1.3 Unit test single-mother clinical trajectories under nominal and prolonged labor
- [x] B1.4 Phase verification and checkpoint (Refer to workflow.md)

## B2 — Neonatal Spawning & Dual-Patient Tracking

- [x] B2.1 Implement delivery event trigger dynamically instantiating `NeonateEntity`
- [x] B2.2 Link mother and infant via `careops-core::LinkedEntityPair` and model shared vs divergent care paths
- [x] B2.3 Test dual-entity telemetry recording, Apgar evaluation, and cot resuscitation allocation
- [x] B2.4 Phase verification and checkpoint (Refer to workflow.md)

## B3 — Birthing Space & Equipment Allocation

- [x] B3.1 Configure capability-based birthing rooms (LDR rooms, pool suites, continuous CTG stations)
- [x] B3.2 Model room reservation, continuous labor occupancy, cleaning turnover, and boarding hold
- [x] B3.3 Test space contention, surge demand, and capacity exhaustion behavior
- [x] B3.4 Phase verification and checkpoint (Refer to workflow.md)

## B4 — Midwifery & Obstetric Staffing Dynamics

- [x] B4.1 Implement 1:1 active labor midwifery care allocation and shift changeover logic
- [x] B4.2 Implement on-call medical team response (Obstetric, Anaesthetic, Paediatric) with call-in distributions
- [x] B4.3 Verify staffing ratio invariants and break/relief coverage
- [x] B4.4 Phase verification and checkpoint (Refer to workflow.md)

## B5 — Acute Escalation & Preemption

- [x] B5.1 Implement Category 1 Emergency Caesarean escalation protocol with 30-minute target deadline
- [x] B5.2 Preempt lower-priority staff/equipment allocations using Kairos preemption primitives
- [x] B5.3 Test time-to-theatre metrics and breached threshold accounting
- [x] B5.4 Phase verification and checkpoint (Refer to workflow.md)

## B6 — Decoupled Egress Handover Routing

- [x] B6.1 Connect Birthing Unit to `PostnatalWardSink`, `OperatingTheatreSink`, `SpecialCareNurserySink`, and `RetrievalSink`
- [x] B6.2 Implement transfer delay, clinical handover communication duration, and downstream boarding holds
- [x] B6.3 Test split egress (e.g. mother to Postnatal, baby to SCN) and verify patient conservation
- [x] B6.4 Phase verification and checkpoint (Refer to workflow.md)

## B7 — Scenario CLI, Arrow Telemetry & Replay Verification

- [x] B7.1 Implement `careops-birthing` CLI runner supporting nominal and surge scenario configurations
- [x] B7.2 Export simulation runs to Arrow IPC and Parquet formats with complete episode telemetry
- [x] B7.3 Verify deterministic replay, benchmark throughput, and record closeout evidence
- [x] B7.4 Phase verification and checkpoint (Refer to workflow.md)
