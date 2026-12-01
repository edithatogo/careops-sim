use careops_core::{
    CapabilitySet, DomainPriorityCategory, PathwayGraph, PriorityRecord, StageDefinition, StageId,
    TransitionRule,
};

#[test]
fn test_dynamic_pathway_execution_and_branching() {
    let mut graph = PathwayGraph::new();

    // Stage 1: Triage
    graph.add_stage(StageDefinition::new(
        "stage_triage",
        "ED Initial Triage",
        CapabilitySet::new().with_space("triage_desk"),
        None,
        180,
        TransitionRule::Next("stage_assessment".into()),
    ));

    // Stage 2: Assessment with branch to either Discharge or Resus/Procedure
    graph.add_stage(StageDefinition::new(
        "stage_assessment",
        "Clinical Assessment",
        CapabilitySet::new().with_space("acute_bay"),
        None,
        1200,
        TransitionRule::Branch(vec![
            (0.8, "stage_discharge".into()),
            (0.2, "stage_theatre".into()),
        ]),
    ));

    // Stage 3: Theatre Procedure
    graph.add_stage(StageDefinition::new(
        "stage_theatre",
        "Acute Operative Intervention",
        CapabilitySet::new().with_space("theatre"),
        None,
        3600,
        TransitionRule::Next("stage_recovery".into()),
    ));

    // Stage 4: Recovery
    graph.add_stage(StageDefinition::new(
        "stage_recovery",
        "Post-Operative Recovery",
        CapabilitySet::new().with_space("recovery_bay"),
        None,
        1800,
        TransitionRule::Complete {
            egress_destination: "inpatient_ward".into(),
        },
    ));

    // Stage 5: Discharge Home
    graph.add_stage(StageDefinition::new(
        "stage_discharge",
        "Disposition & Departure",
        CapabilitySet::new(),
        None,
        600,
        TransitionRule::Complete {
            egress_destination: "home".into(),
        },
    ));

    graph.set_initial_stage("stage_triage");
    assert!(graph.validate().is_ok());

    // Verify stage navigation
    let triage = graph.get_stage(&StageId("stage_triage".into())).unwrap();
    assert_eq!(
        triage.transition,
        TransitionRule::Next("stage_assessment".into())
    );

    let assessment = graph
        .get_stage(&StageId("stage_assessment".into()))
        .unwrap();
    match &assessment.transition {
        TransitionRule::Branch(branches) => {
            assert_eq!(branches.len(), 2);
            assert_eq!(branches[0].1, StageId("stage_discharge".into()));
            assert_eq!(branches[1].1, StageId("stage_theatre".into()));
        }
        _ => panic!("Expected branch"),
    }
}

#[test]
fn test_universal_triage_acuity_mapping() {
    let ed_ats2 = PriorityRecord::new(
        "ATS2",
        DomainPriorityCategory::Emergency,
        "Emergency Life-Threatening",
        4,
        600,
        5.0,
    );

    let theatre_cat1 = PriorityRecord::new(
        "Cat1",
        DomainPriorityCategory::AcuteTheatre,
        "Crash Emergency Caesarean",
        5,
        1800,
        12.0,
    );

    // Theatre Cat 1 has preemption tier 5 which preempts ED ATS 2 (tier 4)
    assert!(theatre_cat1.preempts(&ed_ats2));
    assert!(theatre_cat1 < ed_ats2); // In Ord, higher priority ranks first
}
