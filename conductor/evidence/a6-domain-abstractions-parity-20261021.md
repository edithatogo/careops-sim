# Phase A6 Evidence: Core Clinical Domain Abstractions & Replay Parity — 2026-10-21

**Disposition: ACCEPTED** at the `careops-core` architecture and `careops-ed` compatibility boundaries.

This evidence artifact certifies the successful delivery of `careops-core` workspace crate and the extraction of domain-neutral clinical operational abstractions, layered profile packs, and verified replay parity.

## 1. Domain Abstractions Delivered

1. **Workspace Crate `careops-core`**:
   - Pure native Rust with `#![forbid(unsafe_code)]`.
   - Strict separation of core engine algorithms from clinical jurisdiction policies and physical facility layouts.

2. **Universal Triage & Priority (`careops-core::priority`)**:
   - Unified multi-axis contract: Acuity, Target Window (ticks), and Preemption Tier (Level 1–5).
   - Reconciles ED ATS 1–5, Acute Operating Theatres Cat 1–4, Elective Surgery Waiting List Cat 1–3, Specialist Outpatient Clinics CPC Cat 1–3, and Aeromedical Retrieval Priority 1–3.

3. **Capability-Based Spaces & Equipment (`careops-core::space`)**:
   - `SpaceCapability`, `EquipmentCapability`, `CapabilitySet`, and `SpaceProfile`.
   - `SpaceRegistry` matching engine mapping dynamic demand to capability sets with capacity management.

4. **Procedural Multi-Role Staffing (`careops-core::staffing`)**:
   - `TeamRole`, `StaffRequirement`, `ProcedureSpec`.
   - `StaffRosterPool` enabling atomic team co-allocation (`AllOf`) across multiple clinical disciplines (e.g. Midwife + Obstetrician + Anaesthetist).

5. **Decoupled Egress Sinks & Handover Boundaries (`careops-core::egress`)**:
   - `TransportModality` (Road Ambulance, Patient Transport Van, Rescue Helicopter, RFDS, Taxi, Private).
   - `CrewStream` (Patient Transport Officer, ACP, CCP, Medical Retrieval Team).
   - `HandoverPayload` and `EgressOutcome` (Accepted, BoardingHold, Rejected).
   - `DirectEgressSink` and `CapacityConstrainedEgressSink` modeling downstream backpressure and boarding delays.

6. **Linked Entity Lifecycles (`careops-core::entity`)**:
   - `LinkedEntityPair` and `EntitySpawningRelationship`.
   - `NeonatalBirthRecord` with split and reunion lifecycle management for maternal-infant pairs.

7. **Dynamic Clinical Pathway Graphs (`careops-core::pathway`)**:
   - `StageDefinition`, `StageId`, `TransitionRule` (Next, Branch, Complete).
   - Directed `PathwayGraph` with reachability, cycle bounds, and terminal state validation.

8. **Layered Profile Packs (`profiles/` & `careops-core::profile`)**:
   - Schemas: `profiles/schema/jurisdiction-profile.schema.json` and `profiles/schema/site-profile.schema.json`.
   - Real profiles: `profiles/jurisdictions/qld_health_v1.json`, `profiles/sites/cairns_hospital_v1.json`, `profiles/sites/generic_regional_hospital_v1.json`.
   - Zero hardcoded regional identifiers in core Rust engine.

## 2. Verification and Conformance Gate

1. **Unit & Integration Tests**:
   - `cargo test -p careops-core`: 8 unit tests, 2 integration test suites (`profile_pack_tests`, `pathway_engine_tests`), 100% pass rate.
   - `cargo test -p careops-ed`: 39 unit tests, 29 integration test binaries, 100% pass rate.
   - `cargo test --workspace`: Zero failures, zero compiler warnings.

2. **Deterministic Parity**:
   - Verified that `careops-ed` dependent builds on `careops-core` without altering random streams, sequence numbers, or timestamp arithmetic.
   - Holdout evaluation (`c62_macro_micro_holdout_comparison`), replay concurrency (`c63_compatibility_replay_performance`), and handoff contracts (`c64_handoff_contracts`) remain identical.
