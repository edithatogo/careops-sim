use careops_core::capacity::Capability;
use careops_core::staffing::{
    AssignmentId, AssignmentProtection, InterruptionDecision, StaffAvailability, StaffErrorKind,
    StaffUnit, StaffUnitId, StaffWindow, TaskId, TickInterval,
};

fn cap(value: &str) -> Capability {
    Capability::new(value).unwrap()
}

fn interval(start: u64, end: u64) -> TickInterval {
    TickInterval::new(start, end).unwrap()
}

fn unit(id: &str, windows: Vec<StaffWindow>, breaks: Vec<TickInterval>) -> StaffUnit {
    StaffUnit::new(
        StaffUnitId::new(id).unwrap(),
        [cap("nurse")],
        windows,
        breaks,
    )
    .unwrap()
}

fn roster(units: Vec<StaffUnit>) -> StaffAvailability {
    StaffAvailability::new(units).unwrap()
}

#[test]
fn schedule_and_break_intervals_are_half_open_and_explicit() {
    let calendar = roster(vec![unit(
        "n1",
        vec![StaffWindow::new(interval(10, 40), 0)],
        vec![interval(20, 30)],
    )]);
    let n1 = StaffUnitId::new("n1").unwrap();
    assert!(
        calendar
            .eligible_for(&n1, &[cap("nurse")], interval(10, 20))
            .unwrap()
    );
    assert!(
        !calendar
            .eligible_for(&n1, &[cap("nurse")], interval(20, 21))
            .unwrap()
    );
    assert!(
        calendar
            .eligible_for(&n1, &[cap("nurse")], interval(30, 40))
            .unwrap()
    );
    assert!(
        !calendar
            .eligible_for(&n1, &[cap("nurse")], interval(39, 41))
            .unwrap()
    );
    assert_eq!(calendar.assignments().count(), 0);
}

#[test]
fn overlapping_assignments_for_one_unit_are_rejected_without_mutation() {
    let mut calendar = roster(vec![unit(
        "n1",
        vec![StaffWindow::new(interval(0, 100), 0)],
        vec![],
    )]);
    let staff = StaffUnitId::new("n1").unwrap();
    calendar
        .claim(
            AssignmentId::new("a1").unwrap(),
            TaskId::new("task1").unwrap(),
            staff.clone(),
            interval(10, 30),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap();
    let error = calendar
        .claim(
            AssignmentId::new("a2").unwrap(),
            TaskId::new("task2").unwrap(),
            staff,
            interval(29, 40),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap_err();
    assert_eq!(error.kind, StaffErrorKind::DoubleBooked);
    assert_eq!(calendar.assignments().count(), 1);
}

#[test]
fn adjacent_assignments_do_not_overlap() {
    let mut calendar = roster(vec![unit(
        "n1",
        vec![StaffWindow::new(interval(0, 100), 0)],
        vec![],
    )]);
    let staff = StaffUnitId::new("n1").unwrap();
    for (id, span) in [("a1", interval(10, 20)), ("a2", interval(20, 30))] {
        calendar
            .claim(
                AssignmentId::new(id).unwrap(),
                TaskId::new("task").unwrap(),
                staff.clone(),
                span,
                &[cap("nurse")],
                AssignmentProtection::NONE,
            )
            .unwrap();
    }
    assert_eq!(calendar.assignments().count(), 2);
}

#[test]
fn on_call_response_latency_is_applied_from_each_window_start() {
    let mut calendar = roster(vec![unit(
        "oncall",
        vec![StaffWindow::new(interval(10, 50), 5)],
        vec![],
    )]);
    let staff = StaffUnitId::new("oncall").unwrap();
    assert!(
        !calendar
            .eligible_for(&staff, &[cap("nurse")], interval(14, 20))
            .unwrap()
    );
    assert!(
        calendar
            .eligible_for(&staff, &[cap("nurse")], interval(15, 20))
            .unwrap()
    );
    calendar
        .claim(
            AssignmentId::new("late-call").unwrap(),
            TaskId::new("task").unwrap(),
            staff,
            interval(15, 20),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap();
}

#[test]
fn failed_handover_preserves_old_assignment_and_success_preserves_task() {
    let mut calendar = roster(vec![
        unit("n1", vec![StaffWindow::new(interval(0, 100), 0)], vec![]),
        unit("n2", vec![StaffWindow::new(interval(0, 100), 0)], vec![]),
        unit("n3", vec![StaffWindow::new(interval(0, 100), 0)], vec![]),
    ]);
    let a1 = AssignmentId::new("a1").unwrap();
    calendar
        .claim(
            a1.clone(),
            TaskId::new("task").unwrap(),
            StaffUnitId::new("n1").unwrap(),
            interval(10, 60),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap();
    calendar
        .claim(
            AssignmentId::new("busy").unwrap(),
            TaskId::new("other").unwrap(),
            StaffUnitId::new("n2").unwrap(),
            interval(20, 50),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap();
    let self_handover = calendar
        .handover(
            &a1,
            AssignmentId::new("self-handover").unwrap(),
            StaffUnitId::new("n1").unwrap(),
            30,
            &[cap("nurse")],
        )
        .unwrap_err();
    assert_eq!(self_handover.kind, StaffErrorKind::InvalidHandover);

    let error = calendar
        .handover(
            &a1,
            AssignmentId::new("a2").unwrap(),
            StaffUnitId::new("n2").unwrap(),
            30,
            &[cap("nurse")],
        )
        .unwrap_err();
    assert_eq!(error.kind, StaffErrorKind::DoubleBooked);
    assert_eq!(
        calendar.assignment(&a1).unwrap().interval(),
        interval(10, 60)
    );

    calendar
        .handover(
            &a1,
            AssignmentId::new("a3").unwrap(),
            StaffUnitId::new("n3").unwrap(),
            30,
            &[cap("nurse")],
        )
        .unwrap();
    assert_eq!(
        calendar.assignment(&a1).unwrap().interval(),
        interval(10, 30)
    );
    let replacement = calendar
        .assignment(&AssignmentId::new("a3").unwrap())
        .unwrap();
    assert_eq!(replacement.interval(), interval(30, 60));
    assert_eq!(replacement.task().as_str(), "task");
}

#[test]
fn escort_retention_blocks_release_until_exclusive_end() {
    let mut calendar = roster(vec![unit(
        "escort",
        vec![StaffWindow::new(interval(0, 100), 0)],
        vec![],
    )]);
    let assignment = AssignmentId::new("escort-run").unwrap();
    calendar
        .claim(
            assignment.clone(),
            TaskId::new("transfer").unwrap(),
            StaffUnitId::new("escort").unwrap(),
            interval(10, 40),
            &[cap("nurse")],
            AssignmentProtection {
                escort_retained_until: Some(35),
                non_interruptible_until: None,
            },
        )
        .unwrap();
    assert_eq!(
        calendar.release(&assignment, 34).unwrap_err().kind,
        StaffErrorKind::EscortRetained
    );
    calendar.release(&assignment, 35).unwrap();
    assert_eq!(calendar.assignments().count(), 1);
    assert_eq!(
        calendar.assignment(&assignment).unwrap().interval(),
        interval(10, 35)
    );
    let retrospective = calendar
        .claim(
            AssignmentId::new("retroactive").unwrap(),
            TaskId::new("other").unwrap(),
            StaffUnitId::new("escort").unwrap(),
            interval(34, 35),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap_err();
    assert_eq!(retrospective.kind, StaffErrorKind::DoubleBooked);
}

#[test]
fn interruption_waits_for_non_interruptible_phase_end() {
    let mut calendar = roster(vec![unit(
        "n1",
        vec![StaffWindow::new(interval(0, 100), 0)],
        vec![],
    )]);
    let assignment = AssignmentId::new("procedure").unwrap();
    calendar
        .claim(
            assignment.clone(),
            TaskId::new("procedure-task").unwrap(),
            StaffUnitId::new("n1").unwrap(),
            interval(10, 40),
            &[cap("nurse")],
            AssignmentProtection {
                escort_retained_until: None,
                non_interruptible_until: Some(25),
            },
        )
        .unwrap();
    assert_eq!(
        calendar.interruption_decision(&assignment, 24).unwrap(),
        InterruptionDecision::DeferUntil(25)
    );
    assert_eq!(
        calendar.interruption_decision(&assignment, 25).unwrap(),
        InterruptionDecision::InterruptNow
    );
    assert_eq!(
        calendar.release(&assignment, 24).unwrap_err().kind,
        StaffErrorKind::NonInterruptible
    );
}

#[test]
fn invalid_calendar_and_protection_ranges_are_rejected() {
    let overlapping = StaffUnit::new(
        StaffUnitId::new("n1").unwrap(),
        [cap("nurse")],
        vec![
            StaffWindow::new(interval(0, 20), 0),
            StaffWindow::new(interval(19, 30), 0),
        ],
        vec![],
    )
    .unwrap_err();
    assert_eq!(overlapping.kind, StaffErrorKind::OverlappingWindows);

    let outside_break = StaffUnit::new(
        StaffUnitId::new("n1").unwrap(),
        [cap("nurse")],
        vec![StaffWindow::new(interval(0, 20), 0)],
        vec![interval(20, 21)],
    )
    .unwrap_err();
    assert_eq!(outside_break.kind, StaffErrorKind::BreakOutsideSchedule);

    let mut calendar = roster(vec![unit(
        "n1",
        vec![StaffWindow::new(interval(0, 50), 0)],
        vec![],
    )]);
    let error = calendar
        .claim(
            AssignmentId::new("bad").unwrap(),
            TaskId::new("task").unwrap(),
            StaffUnitId::new("n1").unwrap(),
            interval(10, 30),
            &[cap("nurse")],
            AssignmentProtection {
                escort_retained_until: Some(31),
                non_interruptible_until: None,
            },
        )
        .unwrap_err();
    assert_eq!(error.kind, StaffErrorKind::InvalidInterval);
}

#[test]
fn on_call_readiness_overflow_is_reported() {
    let calendar = roster(vec![unit(
        "overflow-call",
        vec![StaffWindow::new(interval(u64::MAX - 1, u64::MAX), 2)],
        vec![],
    )]);
    let error = calendar
        .eligible_for(
            &StaffUnitId::new("overflow-call").unwrap(),
            &[cap("nurse")],
            interval(u64::MAX - 1, u64::MAX),
        )
        .unwrap_err();
    assert_eq!(error.kind, StaffErrorKind::ArithmeticOverflow);
}

#[test]
fn overlapping_breaks_are_rejected_with_specific_error() {
    let error = StaffUnit::new(
        StaffUnitId::new("n1").unwrap(),
        [cap("nurse")],
        vec![StaffWindow::new(interval(0, 50), 0)],
        vec![interval(10, 20), interval(19, 25)],
    )
    .unwrap_err();
    assert_eq!(error.kind, StaffErrorKind::OverlappingBreaks);
}

#[test]
fn handover_after_protected_phase_carries_only_unexpired_barriers() {
    let mut calendar = roster(vec![
        unit("from", vec![StaffWindow::new(interval(0, 100), 0)], vec![]),
        unit("to", vec![StaffWindow::new(interval(0, 100), 0)], vec![]),
    ]);
    let assignment = AssignmentId::new("procedure").unwrap();
    calendar
        .claim(
            assignment.clone(),
            TaskId::new("task").unwrap(),
            StaffUnitId::new("from").unwrap(),
            interval(10, 60),
            &[cap("nurse")],
            AssignmentProtection {
                escort_retained_until: Some(35),
                non_interruptible_until: Some(25),
            },
        )
        .unwrap();
    calendar
        .handover(
            &assignment,
            AssignmentId::new("replacement").unwrap(),
            StaffUnitId::new("to").unwrap(),
            40,
            &[cap("nurse")],
        )
        .unwrap();
    assert_eq!(
        calendar
            .assignment(&AssignmentId::new("replacement").unwrap())
            .unwrap()
            .protection(),
        AssignmentProtection::NONE
    );
}

#[test]
fn interruption_after_exclusive_assignment_end_is_rejected() {
    let calendar = roster(vec![unit(
        "n1",
        vec![StaffWindow::new(interval(0, 20), 0)],
        vec![],
    )]);
    let mut calendar = calendar;
    let assignment = AssignmentId::new("finished").unwrap();
    calendar
        .claim(
            assignment.clone(),
            TaskId::new("task").unwrap(),
            StaffUnitId::new("n1").unwrap(),
            interval(10, 20),
            &[cap("nurse")],
            AssignmentProtection::NONE,
        )
        .unwrap();
    assert_eq!(
        calendar
            .interruption_decision(&assignment, 20)
            .unwrap_err()
            .kind,
        StaffErrorKind::AssignmentEnded
    );
}
