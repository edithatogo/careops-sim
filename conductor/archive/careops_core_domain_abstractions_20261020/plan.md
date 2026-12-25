# Implementation Plan: Multi-domain core simulation abstractions and egress boundaries

## A0 — Domain Separation & Boundary Contract

- [x] A0.1 Create `careops-core` workspace crate and establish dependency hierarchy with `libs/kairos`
- [x] A0.2 Define clinical domain abstraction boundaries distinguishing core runtime from domain policies
- [x] A0.3 Implement schema and serde loaders for layered JurisdictionProfile and SiteProfile packs
- [x] A0.4 Phase verification and checkpoint (Refer to workflow.md)

## A1 — Dynamic Clinical Pathway & Stage Engine

- [x] A1.1 Implement `StageDefinition`, `StageId`, and directed `PathwayGraph` in `careops-core`
- [x] A1.2 Implement `PriorityRecord` and universal triage mapping across ED (ATS 1–5), Acute Theatres (Cat 1–4), ESWL (Cat 1–3), and Outpatients (CPC Cat 1–3)
- [x] A1.3 Add validation for pathway reachability, cycle bounds, and terminal state transitions
- [x] A1.4 Unit test dynamic pathway execution against synthetic multi-stage trajectories
- [x] A1.5 Phase verification and checkpoint (Refer to workflow.md)

## A2 — Capability-Based Spaces & Equipment Registry

- [x] A2.1 Implement `SpaceCapability`, `EquipmentCapability`, and `SpaceProfile` in `careops-core`
- [x] A2.2 Implement capability matching engine (`request_capabilities(set)` against available inventory)
- [x] A2.3 Add unit tests for space allocation, capability pooling, and contention resolution
- [x] A2.4 Phase verification and checkpoint (Refer to workflow.md)

## A3 — Multi-Role Procedural Staffing Engine

- [x] A3.1 Implement `ProcedureSpec`, `TeamRole`, and composite staffing requirements
- [x] A3.2 Integrate Kairos `ConditionWait::AllOf` and `ConditionWait::AnyOf` for atomic team co-allocation
- [x] A3.3 Verify deadlock freedom and preemption priority in multi-role procedural allocations
- [x] A3.4 Phase verification and checkpoint (Refer to workflow.md)

## A4 — Decoupled Egress Sinks & Handover Boundaries

- [x] A4.1 Implement `EgressSink` trait, `HandoverPayload`, and `EgressEvent` in `careops-core`
- [x] A4.2 Implement `TransportModality` (Road, Air Rescue, RFDS, Taxi, Private) and `CrewStream` (EMT, ACP, CCP, Medical Retrieval Team)
- [x] A4.3 Implement standard sink behaviors: immediate release, delayed transit, and backpressure/boarding holds
- [x] A4.4 Provide mock sinks for Operating Theatres, Inpatient/Postnatal Wards, and External/Boundary Transfers (Inter-district, Private Hospital, GP, UCC, RACF, Interstate, International)
- [x] A4.5 Phase verification and checkpoint (Refer to workflow.md)

## A5 — Linked Entity Lifecycle Abstractions

- [x] A5.1 Implement `LinkedEntityPair`, `EntitySpawningRelationship`, and `ParentChildBinding`
- [x] A5.2 Implement split/join lifecycle logic (independent vs synchronized progression and discharge)
- [x] A5.3 Unit test maternal-neonate dynamic spawning and dual-entity telemetry recording
- [x] A5.4 Phase verification and checkpoint (Refer to workflow.md)

## A6 — `careops-ed` Refactoring & Deterministic Replay Parity

- [x] A6.1 Refactor `careops-ed` to build on `careops-core` dynamic pathways and space capabilities
- [x] A6.2 Execute full ED regression tests (`cargo test -p careops-ed`)
- [x] A6.3 Verify 100% byte-identical replay parity on reference ED fixtures via `deterministic-fixture-review`
- [x] A6.4 Phase verification and checkpoint (Refer to workflow.md)
