//! Neutral physical-resource and staffing snapshots (CC-05).
//!
//! Capability matching is descriptive: it never allocates, reserves, ranks or
//! mutates resources. Allocation and calendar transitions belong to later
//! contracts.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

/// Opaque, stable resource capability identifier.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Capability(String);

impl Capability {
    pub fn new(value: impl Into<String>) -> Result<Self, CapacityError> {
        let value = value.into();
        validate_identifier("capability", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Opaque identifier for one physical capacity unit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceId(String);

impl ResourceId {
    pub fn new(value: impl Into<String>) -> Result<Self, CapacityError> {
        let value = value.into();
        validate_identifier("resource", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Opaque identifier for an independently supplied staff pool.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StaffPoolId(String);

impl StaffPoolId {
    pub fn new(value: impl Into<String>) -> Result<Self, CapacityError> {
        let value = value.into();
        validate_identifier("staff pool", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One physical capacity unit and the capabilities it can supply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityResource {
    id: ResourceId,
    capabilities: BTreeSet<Capability>,
    state: ResourceState,
}

impl CapacityResource {
    pub fn new(
        id: ResourceId,
        capabilities: impl IntoIterator<Item = Capability>,
        state: ResourceState,
    ) -> Self {
        Self {
            id,
            capabilities: capabilities.into_iter().collect(),
            state,
        }
    }

    pub fn id(&self) -> &ResourceId {
        &self.id
    }

    pub fn capabilities(&self) -> &BTreeSet<Capability> {
        &self.capabilities
    }

    pub fn state(&self) -> ResourceState {
        self.state
    }

    /// Whether this resource supplies every requested capability, regardless
    /// of operational state.
    pub fn matches_capabilities(&self, required: &[Capability]) -> bool {
        required
            .iter()
            .all(|capability| self.capabilities.contains(capability))
    }
}

/// The mutually exclusive operational state of one physical resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ResourceState {
    Open,
    Reserved,
    Occupied,
    Cleaning,
    Unavailable,
}

/// A separate pool of staff supply with opaque skill/capability identifiers.
/// This snapshot does not assign pool members to resources or tasks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffPool {
    id: StaffPoolId,
    capabilities: BTreeSet<Capability>,
    staffed_units: u64,
}

impl StaffPool {
    pub fn new(
        id: StaffPoolId,
        capabilities: impl IntoIterator<Item = Capability>,
        staffed_units: u64,
    ) -> Self {
        Self {
            id,
            capabilities: capabilities.into_iter().collect(),
            staffed_units,
        }
    }

    pub fn id(&self) -> &StaffPoolId {
        &self.id
    }

    pub fn staffed_units(&self) -> u64 {
        self.staffed_units
    }

    pub fn matches_capabilities(&self, required: &[Capability]) -> bool {
        required
            .iter()
            .all(|capability| self.capabilities.contains(capability))
    }
}

/// Immutable inventory snapshot for capability queries and state accounting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacitySnapshot {
    resources: Vec<CapacityResource>,
    staff_pools: Vec<StaffPool>,
    staffed_units: u64,
}

impl CapacitySnapshot {
    pub fn new(
        mut resources: Vec<CapacityResource>,
        mut staff_pools: Vec<StaffPool>,
    ) -> Result<Self, CapacityError> {
        resources.sort_by(|left, right| left.id.cmp(&right.id));
        staff_pools.sort_by(|left, right| left.id.cmp(&right.id));

        for pair in resources.windows(2) {
            if pair[0].id == pair[1].id {
                return Err(CapacityError::new(
                    CapacityErrorKind::DuplicateResourceId,
                    format!("duplicate resource id '{}'", pair[0].id.as_str()),
                ));
            }
        }
        for pair in staff_pools.windows(2) {
            if pair[0].id == pair[1].id {
                return Err(CapacityError::new(
                    CapacityErrorKind::DuplicateStaffPoolId,
                    format!("duplicate staff pool id '{}'", pair[0].id.as_str()),
                ));
            }
        }

        let staffed_units = staff_pools.iter().try_fold(0_u64, |sum, pool| {
            sum.checked_add(pool.staffed_units).ok_or_else(|| {
                CapacityError::new(
                    CapacityErrorKind::StaffCountOverflow,
                    "staffed unit total overflows u64",
                )
            })
        })?;

        Ok(Self {
            resources,
            staff_pools,
            staffed_units,
        })
    }

    pub fn resources(&self) -> &[CapacityResource] {
        &self.resources
    }

    pub fn staff_pools(&self) -> &[StaffPool] {
        &self.staff_pools
    }

    /// Returns every resource with the requested capabilities, including
    /// resources that are not currently open.
    pub fn resources_matching(&self, required: &[Capability]) -> Vec<&CapacityResource> {
        self.resources
            .iter()
            .filter(|resource| resource.matches_capabilities(required))
            .collect()
    }

    /// Returns open resources with the requested capabilities. State filtering
    /// remains separate from the capability relation itself.
    pub fn open_resources_matching(&self, required: &[Capability]) -> Vec<&CapacityResource> {
        self.resources
            .iter()
            .filter(|resource| {
                resource.state == ResourceState::Open && resource.matches_capabilities(required)
            })
            .collect()
    }

    pub fn staff_pools_matching(&self, required: &[Capability]) -> Vec<&StaffPool> {
        self.staff_pools
            .iter()
            .filter(|pool| pool.matches_capabilities(required))
            .collect()
    }

    pub fn state_counts(&self) -> ResourceStateCounts {
        let mut counts = ResourceStateCounts {
            physical_resources: self.resources.len(),
            staffed_pools: self.staff_pools.len(),
            staffed_units: self.staffed_units,
            ..ResourceStateCounts::default()
        };

        for resource in &self.resources {
            match resource.state {
                ResourceState::Open => counts.open += 1,
                ResourceState::Reserved => counts.reserved += 1,
                ResourceState::Occupied => counts.occupied += 1,
                ResourceState::Cleaning => counts.cleaning += 1,
                ResourceState::Unavailable => counts.unavailable += 1,
            }
        }
        counts
    }
}

/// Physical resource-state partition and separately counted staff supply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceStateCounts {
    pub physical_resources: usize,
    pub open: usize,
    pub reserved: usize,
    pub occupied: usize,
    pub cleaning: usize,
    pub unavailable: usize,
    pub staffed_pools: usize,
    pub staffed_units: u64,
}

impl ResourceStateCounts {
    /// Returns true when operational states account for every physical unit
    /// exactly once. Staff pools are intentionally excluded from this total.
    pub fn conserves_physical_resources(&self) -> bool {
        self.open
            .checked_add(self.reserved)
            .and_then(|total| total.checked_add(self.occupied))
            .and_then(|total| total.checked_add(self.cleaning))
            .and_then(|total| total.checked_add(self.unavailable))
            == Some(self.physical_resources)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacityErrorKind {
    InvalidIdentifier,
    DuplicateResourceId,
    DuplicateStaffPoolId,
    StaffCountOverflow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityError {
    pub kind: CapacityErrorKind,
    pub message: String,
}

impl CapacityError {
    fn new(kind: CapacityErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl Display for CapacityError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:?}: {}", self.kind, self.message)
    }
}

impl Error for CapacityError {}

fn validate_identifier(kind: &str, value: &str) -> Result<(), CapacityError> {
    if value.trim().is_empty() || value.trim() != value {
        return Err(CapacityError::new(
            CapacityErrorKind::InvalidIdentifier,
            format!("{kind} identifier must be nonempty and trimmed"),
        ));
    }
    Ok(())
}

/// Explicit schedule status for a half-open absolute-tick calendar interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduledAvailability {
    Open,
    Closed { reason: String },
    Unknown { reason: String },
}

/// One `[start_tick, end_tick)` interval from an adapter-resolved calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityWindow {
    start_tick: u64,
    end_tick: u64,
    availability: ScheduledAvailability,
}

impl CapacityWindow {
    pub fn new(
        start_tick: u64,
        end_tick: u64,
        availability: ScheduledAvailability,
    ) -> Result<Self, CalendarError> {
        if start_tick >= end_tick {
            return Err(CalendarError::new(
                CalendarErrorKind::EmptyInterval,
                "calendar intervals must have positive half-open duration",
            ));
        }
        match &availability {
            ScheduledAvailability::Open => {}
            ScheduledAvailability::Closed { reason }
            | ScheduledAvailability::Unknown { reason }
                if !reason.trim().is_empty() => {}
            ScheduledAvailability::Closed { .. } => {
                return Err(CalendarError::new(
                    CalendarErrorKind::MissingReason,
                    "closed intervals require a nonempty reason",
                ));
            }
            ScheduledAvailability::Unknown { .. } => {
                return Err(CalendarError::new(
                    CalendarErrorKind::MissingReason,
                    "unknown intervals require a nonempty reason",
                ));
            }
        }
        Ok(Self {
            start_tick,
            end_tick,
            availability,
        })
    }

    pub fn start_tick(&self) -> u64 {
        self.start_tick
    }

    pub fn end_tick(&self) -> u64 {
        self.end_tick
    }

    pub fn availability(&self) -> &ScheduledAvailability {
        &self.availability
    }
}

/// Explicit per-resource intervals. Missing schedules and gaps resolve to
/// `Unknown`; they never default to open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapacityCalendar {
    windows: BTreeMap<ResourceId, Vec<CapacityWindow>>,
}

impl CapacityCalendar {
    pub fn new(
        entries: impl IntoIterator<Item = (ResourceId, CapacityWindow)>,
    ) -> Result<Self, CalendarError> {
        let mut windows: BTreeMap<ResourceId, Vec<CapacityWindow>> = BTreeMap::new();
        for (resource_id, window) in entries {
            windows.entry(resource_id).or_default().push(window);
        }
        for (resource_id, resource_windows) in &mut windows {
            resource_windows.sort_by_key(CapacityWindow::start_tick);
            for pair in resource_windows.windows(2) {
                if pair[0].end_tick > pair[1].start_tick {
                    return Err(CalendarError::new(
                        CalendarErrorKind::OverlappingIntervals,
                        format!(
                            "calendar intervals overlap for resource '{}'",
                            resource_id.as_str()
                        ),
                    ));
                }
            }
        }
        Ok(Self { windows })
    }

    pub fn windows_for(&self, resource_id: &ResourceId) -> &[CapacityWindow] {
        self.windows
            .get(resource_id)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn availability_at(&self, resource_id: &ResourceId, tick: u64) -> ScheduledAvailability {
        self.windows_for(resource_id)
            .iter()
            .find(|window| window.start_tick <= tick && tick < window.end_tick)
            .map(|window| window.availability.clone())
            .unwrap_or_else(|| ScheduledAvailability::Unknown {
                reason: "no explicit calendar interval covers this resource and tick".to_owned(),
            })
    }
}

impl CapacitySnapshot {
    /// Read-only eligibility query. A closure blocks new work without changing
    /// the snapshot's existing Occupied or Reserved states.
    pub fn available_resources_at(
        &self,
        required: &[Capability],
        tick: u64,
        calendar: &CapacityCalendar,
    ) -> Vec<&CapacityResource> {
        self.resources
            .iter()
            .filter(|resource| {
                resource.state == ResourceState::Open
                    && resource.matches_capabilities(required)
                    && calendar.availability_at(&resource.id, tick) == ScheduledAvailability::Open
            })
            .collect()
    }
}

/// An absolute/UTC minute paired with an adapter-supplied offset for local
/// display. The UTC instant remains available to distinguish repeated minutes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExplicitOffsetInstant {
    pub utc_minute: i64,
    pub offset_minutes: i64,
}

impl ExplicitOffsetInstant {
    pub fn local_minute(self) -> Result<i64, CalendarError> {
        self.utc_minute
            .checked_add(self.offset_minutes)
            .ok_or_else(|| {
                CalendarError::new(
                    CalendarErrorKind::OffsetOverflow,
                    "UTC minute plus explicit offset overflows i64",
                )
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarErrorKind {
    EmptyInterval,
    OverlappingIntervals,
    MissingReason,
    OffsetOverflow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarError {
    pub kind: CalendarErrorKind,
    pub message: String,
}

impl CalendarError {
    fn new(kind: CalendarErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl Display for CalendarError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:?}: {}", self.kind, self.message)
    }
}

impl Error for CalendarError {}
