//! A2.3 production tests for explicit calendar availability and lifecycle safety.

use std::collections::BTreeMap;

use careops_core::registry::capacity::{
    CalendarErrorKind, Capability, CapacityCalendar, CapacityResource, CapacitySnapshot,
    CapacityWindow, ExplicitOffsetInstant, ResourceId, ResourceState, ScheduledAvailability,
    StaffPool, StaffPoolId,
};
use serde::Deserialize;

const FIXTURE: &str = include_str!("fixtures/capacity_lifecycle_cases.json");
const A21_FIXTURE: &str = include_str!("fixtures/capacity_calendar_cases.json");

#[derive(Debug, Deserialize)]
struct Fixture {
    schema_version: u32,
    resource_cases: Vec<ResourceCase>,
    windows: Vec<WindowCase>,
    boundary_cases: Vec<BoundaryCase>,
    demand_case: DemandCase,
    invalid_cases: Vec<InvalidCase>,
}

#[derive(Debug, Deserialize)]
struct ResourceCase {
    case_id: String,
    resource_id: String,
    state: String,
    required_capabilities: Vec<String>,
    tick: u64,
    expected_calendar: String,
    expected_available: bool,
    expected_state_after_query: String,
}

#[derive(Debug, Deserialize)]
struct WindowCase {
    resource_id: String,
    start: u64,
    end: u64,
    status: String,
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BoundaryCase {
    resource_id: String,
    tick: u64,
    expected: String,
}

#[derive(Debug, Deserialize)]
struct DemandCase {
    case_id: String,
    demand_units: u64,
    resource_id: String,
    state: String,
    expected_open_capacity: usize,
    expected_unavailable_capacity: usize,
}

#[derive(Debug, Deserialize)]
struct InvalidCase {
    case_id: String,
    start: Option<u64>,
    end: Option<u64>,
    resource_id: Option<String>,
    windows: Option<Vec<[u64; 2]>>,
}

#[derive(Debug, Deserialize)]
struct A21CalendarFixture {
    calendar_cases: Vec<A21CalendarCase>,
}

#[derive(Debug, Deserialize)]
struct A21CalendarCase {
    case_id: String,
    samples: Vec<A21CalendarSample>,
    expected_wall_gap: Option<[i64; 2]>,
    expected_distinct_utc_instants: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct A21CalendarSample {
    utc_minute: i64,
    offset_minutes: i64,
    expected_local_minute: i64,
}

fn fixture() -> Fixture {
    serde_json::from_str(FIXTURE).expect("A2.3 lifecycle fixture parses")
}

fn state(value: &str) -> ResourceState {
    match value {
        "open" => ResourceState::Open,
        "reserved" => ResourceState::Reserved,
        "occupied" => ResourceState::Occupied,
        "cleaning" => ResourceState::Cleaning,
        "unavailable" => ResourceState::Unavailable,
        other => panic!("unknown fixture state: {other}"),
    }
}

fn scheduled(value: &str, reason: Option<&str>) -> ScheduledAvailability {
    match value {
        "open" => ScheduledAvailability::Open,
        "closed" => ScheduledAvailability::Closed {
            reason: reason.expect("closed fixture needs reason").to_owned(),
        },
        "unknown" => ScheduledAvailability::Unknown {
            reason: reason.expect("unknown fixture needs reason").to_owned(),
        },
        other => panic!("unknown fixture schedule state: {other}"),
    }
}

fn scheduled_name(value: &ScheduledAvailability) -> &'static str {
    match value {
        ScheduledAvailability::Open => "open",
        ScheduledAvailability::Closed { .. } => "closed",
        ScheduledAvailability::Unknown { .. } => "unknown",
    }
}

#[test]
fn calendar_intervals_are_half_open_and_missing_coverage_is_unknown() {
    let fixture = fixture();
    assert_eq!(fixture.schema_version, 1);
    let windows: Vec<(ResourceId, CapacityWindow)> = fixture
        .windows
        .iter()
        .map(|window| {
            let availability = scheduled(&window.status, window.reason.as_deref());
            (
                ResourceId::new(window.resource_id.clone()).unwrap(),
                CapacityWindow::new(window.start, window.end, availability).unwrap(),
            )
        })
        .collect();
    let calendar = CapacityCalendar::new(windows).unwrap();

    for case in fixture.boundary_cases {
        let id = ResourceId::new(case.resource_id.clone()).unwrap();
        assert_eq!(
            scheduled_name(&calendar.availability_at(&id, case.tick)),
            case.expected,
            "{} at tick {}",
            case.resource_id,
            case.tick
        );
    }
    assert_eq!(
        scheduled_name(&calendar.availability_at(&ResourceId::new("no.calendar").unwrap(), 5)),
        "unknown"
    );
}

#[test]
fn closure_maintenance_and_cleaning_block_new_work_without_evicting_state() {
    let fixture = fixture();
    let resources = fixture
        .resource_cases
        .iter()
        .map(|case| {
            CapacityResource::new(
                ResourceId::new(case.resource_id.clone()).unwrap(),
                case.required_capabilities
                    .iter()
                    .map(|value| Capability::new(value.clone()).unwrap()),
                state(&case.state),
            )
        })
        .collect();
    let staff = StaffPool::new(StaffPoolId::new("staff.synthetic").unwrap(), [], 0);
    let snapshot = CapacitySnapshot::new(resources, vec![staff]).unwrap();
    let windows: Vec<(ResourceId, CapacityWindow)> = fixture
        .windows
        .iter()
        .map(|window| {
            (
                ResourceId::new(window.resource_id.clone()).unwrap(),
                CapacityWindow::new(
                    window.start,
                    window.end,
                    scheduled(&window.status, window.reason.as_deref()),
                )
                .unwrap(),
            )
        })
        .collect();
    let calendar = CapacityCalendar::new(windows).unwrap();
    let original_states: BTreeMap<_, _> = snapshot
        .resources()
        .iter()
        .map(|resource| (resource.id().as_str().to_owned(), resource.state()))
        .collect();

    for case in fixture.resource_cases {
        let id = ResourceId::new(case.resource_id.clone()).unwrap();
        let availability = calendar.availability_at(&id, case.tick);
        assert_eq!(
            scheduled_name(&availability),
            case.expected_calendar,
            "{}",
            case.case_id
        );
        let required: Vec<_> = case
            .required_capabilities
            .iter()
            .map(|value| Capability::new(value.clone()).unwrap())
            .collect();
        let available = snapshot.available_resources_at(&required, case.tick, &calendar);
        assert_eq!(
            available.iter().any(|resource| resource.id() == &id),
            case.expected_available,
            "{}",
            case.case_id
        );
        assert_eq!(
            format!("{:?}", original_states[id.as_str()]).to_lowercase(),
            case.expected_state_after_query,
            "availability query does not mutate lifecycle state"
        );
    }

    let occupied_id = ResourceId::new("space.occupied").unwrap();
    assert!(matches!(
        calendar.availability_at(&occupied_id, 15),
        ScheduledAvailability::Closed { ref reason } if reason == "scheduled closure"
    ));
    assert_eq!(
        snapshot
            .resources_matching(&[Capability::new("monitoring").unwrap()])
            .len(),
        5
    );
}

#[test]
fn unavailable_capacity_is_reported_separately_from_zero_demand() {
    let fixture = fixture();
    let case = fixture.demand_case;
    assert_eq!(case.case_id, "availability.is_not_zero_demand");
    assert_eq!(case.demand_units, 0);
    let resource = CapacityResource::new(
        ResourceId::new(case.resource_id).unwrap(),
        [Capability::new("monitoring").unwrap()],
        state(&case.state),
    );
    let snapshot = CapacitySnapshot::new(vec![resource], Vec::new()).unwrap();
    let counts = snapshot.state_counts();
    assert_eq!(counts.open, case.expected_open_capacity);
    assert_eq!(counts.unavailable, case.expected_unavailable_capacity);
    assert_eq!(counts.physical_resources, 1);
    assert!(counts.conserves_physical_resources());
    // Demand is intentionally absent from CapacitySnapshot and cannot be inferred
    // from its zero open count.
}

#[test]
fn invalid_interval_shapes_and_reasonless_closures_are_rejected() {
    for invalid in fixture().invalid_cases {
        let error = match invalid.case_id.as_str() {
            "calendar.empty_interval" => CapacityWindow::new(
                invalid.start.unwrap(),
                invalid.end.unwrap(),
                ScheduledAvailability::Open,
            )
            .unwrap_err(),
            "calendar.closed_requires_reason" => CapacityWindow::new(
                invalid.start.unwrap(),
                invalid.end.unwrap(),
                ScheduledAvailability::Closed {
                    reason: String::new(),
                },
            )
            .unwrap_err(),
            "calendar.unknown_requires_reason" => CapacityWindow::new(
                invalid.start.unwrap(),
                invalid.end.unwrap(),
                ScheduledAvailability::Unknown {
                    reason: String::new(),
                },
            )
            .unwrap_err(),
            "calendar.overlap" => {
                let resource = ResourceId::new(invalid.resource_id.unwrap()).unwrap();
                let windows: Vec<(ResourceId, CapacityWindow)> = invalid
                    .windows
                    .unwrap()
                    .into_iter()
                    .map(|[start, end]| {
                        (
                            resource.clone(),
                            CapacityWindow::new(start, end, ScheduledAvailability::Open).unwrap(),
                        )
                    })
                    .collect();
                CapacityCalendar::new(windows).unwrap_err()
            }
            other => panic!("unhandled invalid fixture case: {other}"),
        };
        let expected = match invalid.case_id.as_str() {
            "calendar.empty_interval" => CalendarErrorKind::EmptyInterval,
            "calendar.overlap" => CalendarErrorKind::OverlappingIntervals,
            _ => CalendarErrorKind::MissingReason,
        };
        assert_eq!(error.kind, expected, "{}", invalid.case_id);
    }
}

#[test]
fn explicit_offset_adapter_mapping_handles_dst_gap_fold_and_overflow() {
    let fixture: A21CalendarFixture =
        serde_json::from_str(A21_FIXTURE).expect("A2.1 calendar fixtures parse");
    assert_eq!(fixture.calendar_cases.len(), 2);
    let mut cases = BTreeMap::new();

    for case in fixture.calendar_cases {
        for sample in &case.samples {
            assert_eq!(
                ExplicitOffsetInstant {
                    utc_minute: sample.utc_minute,
                    offset_minutes: sample.offset_minutes,
                }
                .local_minute()
                .unwrap(),
                sample.expected_local_minute,
                "{}",
                case.case_id
            );
        }
        cases.insert(case.case_id.clone(), case);
    }
    let spring = cases.get("calendar.synthetic_spring_forward_gap").unwrap();
    assert_eq!(spring.expected_wall_gap, Some([120, 179]));
    let fall = cases
        .get("calendar.synthetic_fall_back_repeated_wall_minute")
        .unwrap();
    assert_eq!(fall.expected_distinct_utc_instants, Some(true));
    assert_ne!(fall.samples[0].utc_minute, fall.samples[1].utc_minute);

    assert_eq!(
        ExplicitOffsetInstant {
            utc_minute: i64::MAX,
            offset_minutes: 1,
        }
        .local_minute()
        .unwrap_err()
        .kind,
        CalendarErrorKind::OffsetOverflow
    );
    assert_eq!(
        ResourceState::Cleaning,
        state("cleaning"),
        "turnover remains an explicit resource state"
    );
}
