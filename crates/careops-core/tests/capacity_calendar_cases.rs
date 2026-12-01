//! A2.1 fixtures bind core capacity behavior to neutral capability/state rules.
//!
//! Shared allocation claims and DST adapter mapping remain oracle-only here;
//! later A3/A2.3 work owns those production behaviors.

use std::collections::{BTreeMap, BTreeSet};

use careops_core::registry::capacity::{
    Capability, CapacityErrorKind, CapacityResource, CapacitySnapshot, ResourceId, ResourceState,
    StaffPool, StaffPoolId,
};
use serde::Deserialize;

const FIXTURE: &str = include_str!("fixtures/capacity_calendar_cases.json");

#[derive(Debug, Deserialize)]
struct Fixture {
    schema_version: u32,
    capability_cases: Vec<CapabilityCase>,
    resource_snapshots: Vec<ResourceSnapshot>,
    shared_pool_cases: Vec<SharedPoolCase>,
    calendar_cases: Vec<CalendarCase>,
}

#[derive(Debug, Deserialize)]
struct CapabilityCase {
    case_id: String,
    required: Vec<String>,
    available: Vec<String>,
    matches: bool,
}

#[derive(Debug, Deserialize)]
struct ResourceSnapshot {
    case_id: String,
    physical_count: usize,
    equipment_overlay_count: usize,
    staff_pool_count: usize,
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    asset_id: String,
    state: String,
    equipment: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct SharedPoolCase {
    case_id: String,
    pool_id: String,
    pool_capacity: usize,
    simultaneous_requests: Vec<Grant>,
    valid_grant_schedules: Vec<Vec<Grant>>,
    expected_peak_claims: usize,
}

#[derive(Clone, Debug, Deserialize)]
struct Grant {
    request_id: String,
    room_id: String,
    start: i64,
    end: i64,
}

#[derive(Debug, Deserialize)]
struct CalendarCase {
    case_id: String,
    samples: Vec<CalendarSample>,
    expected_wall_gap: Option<[i64; 2]>,
    expected_distinct_utc_instants: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct CalendarSample {
    utc_minute: i64,
    offset_minutes: i64,
    expected_local_minute: i64,
}

fn fixture() -> Fixture {
    serde_json::from_str(FIXTURE).expect("A2.1 fixture must parse")
}

fn capabilities(values: &[String]) -> Vec<Capability> {
    values
        .iter()
        .map(|value| Capability::new(value.clone()).expect("fixture capability identifier"))
        .collect()
}

fn fixture_state(value: &str) -> ResourceState {
    match value {
        "open" => ResourceState::Open,
        "reserved" => ResourceState::Reserved,
        "occupied" => ResourceState::Occupied,
        "cleaning" => ResourceState::Cleaning,
        "unavailable" => ResourceState::Unavailable,
        other => panic!("unknown fixture resource state: {other}"),
    }
}

fn peak_claims(grants: &[Grant]) -> usize {
    let boundaries: BTreeSet<_> = grants
        .iter()
        .flat_map(|grant| [grant.start, grant.end])
        .collect();
    boundaries
        .iter()
        .map(|tick| {
            grants
                .iter()
                .filter(|grant| grant.start <= *tick && *tick < grant.end)
                .count()
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn production_capability_matching_requires_every_requested_capability() {
    let fixture = fixture();
    assert_eq!(fixture.schema_version, 1);
    assert_eq!(fixture.capability_cases.len(), 3);

    for case in fixture.capability_cases {
        let resource = CapacityResource::new(
            ResourceId::new(case.case_id.clone()).unwrap(),
            capabilities(&case.available),
            ResourceState::Occupied,
        );
        assert_eq!(
            resource.matches_capabilities(&capabilities(&case.required)),
            case.matches,
            "fixture case {}",
            case.case_id
        );
    }
}

#[test]
fn production_snapshot_conserves_physical_states_and_keeps_overlays_separate() {
    let fixture = fixture();
    assert_eq!(fixture.resource_snapshots.len(), 2);
    let monitoring = Capability::new("monitoring").unwrap();
    let acute_nurse = Capability::new("acute-nurse").unwrap();

    for snapshot in fixture.resource_snapshots {
        let assets: Vec<_> = snapshot
            .assets
            .iter()
            .map(|asset| {
                CapacityResource::new(
                    ResourceId::new(asset.asset_id.clone()).unwrap(),
                    asset
                        .equipment
                        .iter()
                        .map(|capability| Capability::new(capability.clone()).unwrap()),
                    fixture_state(&asset.state),
                )
            })
            .collect();
        let staff_pools = (0..snapshot.staff_pool_count)
            .map(|index| {
                StaffPool::new(
                    StaffPoolId::new(format!("pool-{index}")).unwrap(),
                    [acute_nurse.clone()],
                    1,
                )
            })
            .collect();
        let capacity = CapacitySnapshot::new(assets, staff_pools)
            .expect("fixture IDs and staff counts are valid");
        let counts = capacity.state_counts();

        assert_eq!(
            counts.physical_resources, snapshot.physical_count,
            "{}",
            snapshot.case_id
        );
        assert!(
            counts.conserves_physical_resources(),
            "{}",
            snapshot.case_id
        );
        assert_eq!(counts.staffed_pools, snapshot.staff_pool_count);
        assert_eq!(counts.staffed_units, snapshot.staff_pool_count as u64);
        assert_eq!(
            capacity
                .resources_matching(std::slice::from_ref(&monitoring))
                .len(),
            snapshot.equipment_overlay_count,
            "capability/equipment overlay for {}",
            snapshot.case_id
        );
        assert_eq!(
            capacity
                .staff_pools_matching(std::slice::from_ref(&acute_nurse))
                .len(),
            snapshot.staff_pool_count
        );

        let expected_by_state =
            snapshot
                .assets
                .iter()
                .fold(BTreeMap::new(), |mut counts, asset| {
                    *counts.entry(fixture_state(&asset.state)).or_insert(0_usize) += 1;
                    counts
                });
        assert_eq!(
            counts.open,
            *expected_by_state.get(&ResourceState::Open).unwrap_or(&0)
        );
        assert_eq!(
            counts.reserved,
            *expected_by_state
                .get(&ResourceState::Reserved)
                .unwrap_or(&0)
        );
        assert_eq!(
            counts.occupied,
            *expected_by_state
                .get(&ResourceState::Occupied)
                .unwrap_or(&0)
        );
        assert_eq!(
            counts.cleaning,
            *expected_by_state
                .get(&ResourceState::Cleaning)
                .unwrap_or(&0)
        );
        assert_eq!(
            counts.unavailable,
            *expected_by_state
                .get(&ResourceState::Unavailable)
                .unwrap_or(&0)
        );
    }
}

#[test]
fn open_filter_is_separate_from_capability_matching() {
    let resources = vec![
        CapacityResource::new(
            ResourceId::new("space.open").unwrap(),
            [Capability::new("monitoring").unwrap()],
            ResourceState::Open,
        ),
        CapacityResource::new(
            ResourceId::new("space.occupied").unwrap(),
            [Capability::new("monitoring").unwrap()],
            ResourceState::Occupied,
        ),
    ];
    let capacity = CapacitySnapshot::new(resources, Vec::new()).unwrap();
    let required = [Capability::new("monitoring").unwrap()];
    assert_eq!(capacity.resources_matching(&required).len(), 2);
    assert_eq!(capacity.open_resources_matching(&required).len(), 1);
    assert_eq!(capacity.open_resources_matching(&[]).len(), 1);
}

#[test]
fn snapshot_rejects_duplicate_ids_and_zero_staff_is_valid() {
    let duplicate_resources = vec![
        CapacityResource::new(
            ResourceId::new("space.duplicate").unwrap(),
            [],
            ResourceState::Open,
        ),
        CapacityResource::new(
            ResourceId::new("space.duplicate").unwrap(),
            [],
            ResourceState::Open,
        ),
    ];
    let error = CapacitySnapshot::new(duplicate_resources, Vec::new()).unwrap_err();
    assert_eq!(error.kind, CapacityErrorKind::DuplicateResourceId);

    let duplicate_pools = vec![
        StaffPool::new(StaffPoolId::new("staff.duplicate").unwrap(), [], 1),
        StaffPool::new(StaffPoolId::new("staff.duplicate").unwrap(), [], 1),
    ];
    let error = CapacitySnapshot::new(Vec::new(), duplicate_pools).unwrap_err();
    assert_eq!(error.kind, CapacityErrorKind::DuplicateStaffPoolId);

    let zero_staff = StaffPool::new(
        StaffPoolId::new("staff.empty").unwrap(),
        [Capability::new("acute-nurse").unwrap()],
        0,
    );
    let snapshot = CapacitySnapshot::new(Vec::new(), vec![zero_staff]).unwrap();
    assert_eq!(snapshot.state_counts().physical_resources, 0);
    assert_eq!(snapshot.state_counts().staffed_units, 0);
    assert_eq!(
        snapshot
            .staff_pools_matching(&[Capability::new("acute-nurse").unwrap()])
            .len(),
        1
    );
}

#[test]
fn identifiers_and_staff_unit_aggregation_fail_closed() {
    let overflowing_counts = careops_core::registry::capacity::ResourceStateCounts {
        physical_resources: usize::MAX,
        open: usize::MAX,
        reserved: 1,
        ..Default::default()
    };
    assert!(!overflowing_counts.conserves_physical_resources());

    assert_eq!(
        ResourceId::new(" padded ").unwrap_err().kind,
        CapacityErrorKind::InvalidIdentifier
    );
    assert_eq!(
        Capability::new(" ").unwrap_err().kind,
        CapacityErrorKind::InvalidIdentifier
    );

    let pools = vec![
        StaffPool::new(StaffPoolId::new("pool.a").unwrap(), [], u64::MAX),
        StaffPool::new(StaffPoolId::new("pool.b").unwrap(), [], 1),
    ];
    assert_eq!(
        CapacitySnapshot::new(Vec::new(), pools).unwrap_err().kind,
        CapacityErrorKind::StaffCountOverflow
    );
}

#[test]
fn shared_staff_pool_oracle_defines_no_double_booking_schedules() {
    let fixture = fixture();
    assert_eq!(fixture.shared_pool_cases.len(), 1);

    for case in fixture.shared_pool_cases {
        assert_eq!(case.pool_id, "staff.acute-nurse");
        assert_eq!(case.pool_capacity, 1);
        assert_eq!(case.simultaneous_requests.len(), 2);
        assert_ne!(
            case.simultaneous_requests[0].room_id, case.simultaneous_requests[1].room_id,
            "requests use separate rooms but the same staff pool"
        );
        assert!(peak_claims(&case.simultaneous_requests) > case.pool_capacity);
        assert_eq!(case.valid_grant_schedules.len(), 2, "{}", case.case_id);

        for schedule in case.valid_grant_schedules {
            let request_ids: BTreeSet<_> = schedule.iter().map(|grant| &grant.request_id).collect();
            assert_eq!(
                request_ids.len(),
                2,
                "both requests eventually receive service"
            );
            assert!(schedule.iter().all(|grant| grant.start < grant.end));
            assert!(
                schedule.iter().any(|grant| grant.room_id == "space-a")
                    && schedule.iter().any(|grant| grant.room_id == "space-b")
            );
            assert_eq!(peak_claims(&schedule), case.expected_peak_claims);
            assert!(peak_claims(&schedule) <= case.pool_capacity);
        }
    }
}

#[test]
fn explicit_offset_dst_oracle_preserves_gap_and_fold_instants() {
    let fixture = fixture();
    assert_eq!(fixture.calendar_cases.len(), 2);
    let mut cases_by_id = BTreeMap::new();

    for case in fixture.calendar_cases {
        for sample in &case.samples {
            assert_eq!(
                sample.utc_minute + sample.offset_minutes,
                sample.expected_local_minute
            );
        }
        cases_by_id.insert(case.case_id.clone(), case);
    }

    let spring = cases_by_id
        .get("calendar.synthetic_spring_forward_gap")
        .unwrap();
    let first = &spring.samples[0];
    let second = &spring.samples[1];
    assert_eq!(
        second.expected_local_minute - first.expected_local_minute,
        61
    );
    assert_eq!(
        spring.expected_wall_gap,
        Some([
            first.expected_local_minute + 1,
            second.expected_local_minute - 1
        ])
    );

    let fall = cases_by_id
        .get("calendar.synthetic_fall_back_repeated_wall_minute")
        .unwrap();
    assert_ne!(fall.samples[0].utc_minute, fall.samples[1].utc_minute);
    assert_eq!(
        fall.samples[0].expected_local_minute,
        fall.samples[1].expected_local_minute
    );
    assert_eq!(fall.expected_distinct_utc_instants, Some(true));
}
