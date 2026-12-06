//! Neutral, explicit staff availability and assignment ledger (A3.3).
//!
//! Calendars use absolute simulation ticks and half-open intervals. This module
//! does not resolve local time, infer missing schedules, or make clinical
//! priority or eligibility decisions.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

use super::capacity::Capability;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StaffUnitId(String);

impl StaffUnitId {
    pub fn new(value: impl Into<String>) -> Result<Self, StaffError> {
        let value = value.into();
        validate_id("staff unit", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssignmentId(String);

impl AssignmentId {
    pub fn new(value: impl Into<String>) -> Result<Self, StaffError> {
        let value = value.into();
        validate_id("assignment", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(String);

impl TaskId {
    pub fn new(value: impl Into<String>) -> Result<Self, StaffError> {
        let value = value.into();
        validate_id("task", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TickInterval {
    start: u64,
    end: u64,
}

impl TickInterval {
    pub fn new(start: u64, end: u64) -> Result<Self, StaffError> {
        if start >= end {
            return Err(StaffError::new(
                StaffErrorKind::InvalidInterval,
                "tick intervals must have positive half-open duration",
            ));
        }
        Ok(Self { start, end })
    }

    pub fn start(self) -> u64 {
        self.start
    }

    pub fn end(self) -> u64 {
        self.end
    }

    fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
}

/// Explicit staff schedule window. Response latency delays eligibility from
/// `interval.start`; zero is ordinary on-duty availability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaffWindow {
    interval: TickInterval,
    response_latency: u64,
}

impl StaffWindow {
    pub fn new(interval: TickInterval, response_latency: u64) -> Self {
        Self {
            interval,
            response_latency,
        }
    }

    pub fn interval(self) -> TickInterval {
        self.interval
    }

    pub fn response_latency(self) -> u64 {
        self.response_latency
    }
}

/// One synthetic staff unit with explicit availability windows and breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffUnit {
    id: StaffUnitId,
    capabilities: BTreeSet<Capability>,
    windows: Vec<StaffWindow>,
    breaks: Vec<TickInterval>,
}

impl StaffUnit {
    pub fn new(
        id: StaffUnitId,
        capabilities: impl IntoIterator<Item = Capability>,
        mut windows: Vec<StaffWindow>,
        mut breaks: Vec<TickInterval>,
    ) -> Result<Self, StaffError> {
        windows.sort_by_key(|window| window.interval.start);
        ensure_non_overlapping(
            windows.iter().map(|window| window.interval),
            StaffErrorKind::OverlappingWindows,
        )?;
        breaks.sort();
        ensure_non_overlapping(breaks.iter().copied(), StaffErrorKind::OverlappingBreaks)?;
        for break_interval in &breaks {
            if !windows
                .iter()
                .any(|window| window.interval.contains(*break_interval))
            {
                return Err(StaffError::new(
                    StaffErrorKind::BreakOutsideSchedule,
                    "each break must fit within one explicit staff window",
                ));
            }
        }
        Ok(Self {
            id,
            capabilities: capabilities.into_iter().collect(),
            windows,
            breaks,
        })
    }

    pub fn id(&self) -> &StaffUnitId {
        &self.id
    }

    pub fn capabilities(&self) -> &BTreeSet<Capability> {
        &self.capabilities
    }

    pub fn windows(&self) -> &[StaffWindow] {
        &self.windows
    }

    pub fn breaks(&self) -> &[TickInterval] {
        &self.breaks
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssignmentProtection {
    /// Keep an escort assignment reserved through this exclusive end tick.
    pub escort_retained_until: Option<u64>,
    /// Interruption is deferred until this exclusive procedure-phase end tick.
    pub non_interruptible_until: Option<u64>,
}

impl AssignmentProtection {
    pub const NONE: Self = Self {
        escort_retained_until: None,
        non_interruptible_until: None,
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffAssignment {
    id: AssignmentId,
    task: TaskId,
    staff: StaffUnitId,
    interval: TickInterval,
    protection: AssignmentProtection,
}

impl StaffAssignment {
    pub fn id(&self) -> &AssignmentId {
        &self.id
    }

    pub fn task(&self) -> &TaskId {
        &self.task
    }

    pub fn staff(&self) -> &StaffUnitId {
        &self.staff
    }

    pub fn interval(&self) -> TickInterval {
        self.interval
    }

    pub fn protection(&self) -> AssignmentProtection {
        self.protection
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptionDecision {
    InterruptNow,
    DeferUntil(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaffErrorKind {
    InvalidIdentifier,
    InvalidInterval,
    OverlappingWindows,
    BreakOutsideSchedule,
    OverlappingBreaks,
    MissingStaffUnit,
    MissingAssignment,
    DuplicateStaffUnit,
    DuplicateAssignment,
    OutsideSchedule,
    DoubleBooked,
    InvalidHandover,
    AssignmentEnded,
    EscortRetained,
    NonInterruptible,
    ArithmeticOverflow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffError {
    pub kind: StaffErrorKind,
    pub message: String,
}

impl StaffError {
    fn new(kind: StaffErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl Display for StaffError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:?}: {}", self.kind, self.message)
    }
}

impl Error for StaffError {}

/// Deterministic roster and exclusive assignment ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaffAvailability {
    units: BTreeMap<StaffUnitId, StaffUnit>,
    assignments: BTreeMap<AssignmentId, StaffAssignment>,
}

impl StaffAvailability {
    pub fn new(units: impl IntoIterator<Item = StaffUnit>) -> Result<Self, StaffError> {
        let mut roster = Self::default();
        for unit in units {
            let id = unit.id.clone();
            if roster.units.insert(id.clone(), unit).is_some() {
                return Err(StaffError::new(
                    StaffErrorKind::DuplicateStaffUnit,
                    format!("duplicate staff unit '{}'", id.as_str()),
                ));
            }
        }
        Ok(roster)
    }

    pub fn units(&self) -> impl Iterator<Item = &StaffUnit> {
        self.units.values()
    }

    pub fn assignments(&self) -> impl Iterator<Item = &StaffAssignment> {
        self.assignments.values()
    }

    pub fn assignment(&self, id: &AssignmentId) -> Option<&StaffAssignment> {
        self.assignments.get(id)
    }

    /// True only when the requested capability and complete interval are
    /// explicitly scheduled, clear of breaks, and past any response latency.
    pub fn eligible_for(
        &self,
        staff_id: &StaffUnitId,
        required: &[Capability],
        interval: TickInterval,
    ) -> Result<bool, StaffError> {
        let staff = self.units.get(staff_id).ok_or_else(|| {
            StaffError::new(
                StaffErrorKind::MissingStaffUnit,
                format!("unknown staff unit '{}'", staff_id.as_str()),
            )
        })?;
        if !required
            .iter()
            .all(|capability| staff.capabilities.contains(capability))
        {
            return Ok(false);
        }
        let Some(window) = staff
            .windows
            .iter()
            .find(|window| window.interval.contains(interval))
        else {
            return Ok(false);
        };
        let ready_at = window
            .interval
            .start
            .checked_add(window.response_latency)
            .ok_or_else(|| {
                StaffError::new(
                    StaffErrorKind::ArithmeticOverflow,
                    "on-call readiness tick overflows u64",
                )
            })?;
        if interval.start < ready_at {
            return Ok(false);
        }
        if staff
            .breaks
            .iter()
            .any(|break_interval| break_interval.overlaps(interval))
        {
            return Ok(false);
        }
        Ok(true)
    }

    /// Insert one complete assignment. Validation occurs before mutation, so a
    /// failed claim cannot create a partial or overlapping booking.
    pub fn claim(
        &mut self,
        id: AssignmentId,
        task: TaskId,
        staff: StaffUnitId,
        interval: TickInterval,
        required: &[Capability],
        protection: AssignmentProtection,
    ) -> Result<(), StaffError> {
        if self.assignments.contains_key(&id) {
            return Err(StaffError::new(
                StaffErrorKind::DuplicateAssignment,
                format!("assignment '{}' already exists", id.as_str()),
            ));
        }
        validate_protection(interval, protection)?;
        if !self.eligible_for(&staff, required, interval)? {
            return Err(StaffError::new(
                StaffErrorKind::OutsideSchedule,
                "staff unit is not eligible for the complete requested interval",
            ));
        }
        if self
            .assignments
            .values()
            .any(|assignment| assignment.staff == staff && assignment.interval.overlaps(interval))
        {
            return Err(StaffError::new(
                StaffErrorKind::DoubleBooked,
                format!(
                    "staff unit '{}' has an overlapping assignment",
                    staff.as_str()
                ),
            ));
        }
        self.assignments.insert(
            id.clone(),
            StaffAssignment {
                id,
                task,
                staff,
                interval,
                protection,
            },
        );
        Ok(())
    }

    /// Release or truncate an assignment at `now`. Escort and protected phase
    /// barriers are checked before the ledger is changed.
    pub fn release(&mut self, id: &AssignmentId, now: u64) -> Result<(), StaffError> {
        let assignment = self.assignments.get(id).ok_or_else(|| {
            StaffError::new(
                StaffErrorKind::MissingAssignment,
                format!("unknown assignment '{}'", id.as_str()),
            )
        })?;
        if now < assignment.interval.start {
            return Err(StaffError::new(
                StaffErrorKind::InvalidInterval,
                "cannot release an assignment before it starts",
            ));
        }
        if now >= assignment.interval.end {
            return Ok(());
        }
        if let Some(until) = assignment.protection.escort_retained_until {
            if now < until {
                return Err(StaffError::new(
                    StaffErrorKind::EscortRetained,
                    format!("escort assignment is retained until tick {until}"),
                ));
            }
        }
        if let Some(until) = assignment.protection.non_interruptible_until {
            if now < until {
                return Err(StaffError::new(
                    StaffErrorKind::NonInterruptible,
                    format!("procedure phase remains protected until tick {until}"),
                ));
            }
        }
        if now == assignment.interval.start {
            self.assignments.remove(id);
        } else if let Some(assignment) = self.assignments.get_mut(id) {
            assignment.interval.end = now;
            assignment.protection = AssignmentProtection::NONE;
        }
        Ok(())
    }

    /// Determine whether interruption is immediate or must wait for a declared
    /// non-interruptible phase. This does not apply urgency or preempt work.
    pub fn interruption_decision(
        &self,
        id: &AssignmentId,
        now: u64,
    ) -> Result<InterruptionDecision, StaffError> {
        let assignment = self.assignments.get(id).ok_or_else(|| {
            StaffError::new(
                StaffErrorKind::MissingAssignment,
                format!("unknown assignment '{}'", id.as_str()),
            )
        })?;
        if now < assignment.interval.start {
            return Err(StaffError::new(
                StaffErrorKind::InvalidInterval,
                "cannot interrupt an assignment before it starts",
            ));
        }
        if now >= assignment.interval.end {
            return Err(StaffError::new(
                StaffErrorKind::AssignmentEnded,
                "cannot interrupt an assignment after its exclusive end tick",
            ));
        }
        Ok(match assignment.protection.non_interruptible_until {
            Some(until) if now < until => InterruptionDecision::DeferUntil(until),
            _ => InterruptionDecision::InterruptNow,
        })
    }

    /// Atomically hand the same task to an eligible, free staff unit at `tick`.
    /// The old assignment ends at the tick and the new interval starts there.
    pub fn handover(
        &mut self,
        from: &AssignmentId,
        replacement_id: AssignmentId,
        replacement_staff: StaffUnitId,
        tick: u64,
        required: &[Capability],
    ) -> Result<(), StaffError> {
        if self.assignments.contains_key(&replacement_id) {
            return Err(StaffError::new(
                StaffErrorKind::DuplicateAssignment,
                format!("assignment '{}' already exists", replacement_id.as_str()),
            ));
        }
        let original = self.assignments.get(from).cloned().ok_or_else(|| {
            StaffError::new(
                StaffErrorKind::MissingAssignment,
                format!("unknown assignment '{}'", from.as_str()),
            )
        })?;
        if tick <= original.interval.start || tick >= original.interval.end {
            return Err(StaffError::new(
                StaffErrorKind::InvalidHandover,
                "handover tick must be inside the active assignment",
            ));
        }
        if replacement_staff == original.staff {
            return Err(StaffError::new(
                StaffErrorKind::InvalidHandover,
                "handover requires a different staff unit",
            ));
        }
        if original
            .protection
            .non_interruptible_until
            .is_some_and(|until| tick < until)
        {
            return Err(StaffError::new(
                StaffErrorKind::NonInterruptible,
                "handover is deferred until the non-interruptible phase ends",
            ));
        }
        let replacement_interval = TickInterval {
            start: tick,
            end: original.interval.end,
        };
        let replacement_protection = AssignmentProtection {
            escort_retained_until: original
                .protection
                .escort_retained_until
                .filter(|until| *until > tick),
            non_interruptible_until: original
                .protection
                .non_interruptible_until
                .filter(|until| *until > tick),
        };
        validate_protection(replacement_interval, replacement_protection)?;
        if !self.eligible_for(&replacement_staff, required, replacement_interval)? {
            return Err(StaffError::new(
                StaffErrorKind::OutsideSchedule,
                "replacement staff unit is not eligible for the remaining interval",
            ));
        }
        if self.assignments.values().any(|assignment| {
            assignment.id != *from
                && assignment.staff == replacement_staff
                && assignment.interval.overlaps(replacement_interval)
        }) {
            return Err(StaffError::new(
                StaffErrorKind::DoubleBooked,
                format!(
                    "replacement staff unit '{}' has an overlapping assignment",
                    replacement_staff.as_str()
                ),
            ));
        }

        let current = self.assignments.get_mut(from).expect("validated above");
        current.interval.end = tick;
        current.protection.escort_retained_until = None;
        current.protection.non_interruptible_until = None;
        self.assignments.insert(
            replacement_id.clone(),
            StaffAssignment {
                id: replacement_id,
                task: original.task,
                staff: replacement_staff,
                interval: replacement_interval,
                protection: replacement_protection,
            },
        );
        Ok(())
    }
}

fn validate_protection(
    interval: TickInterval,
    protection: AssignmentProtection,
) -> Result<(), StaffError> {
    for until in [
        protection.escort_retained_until,
        protection.non_interruptible_until,
    ]
    .into_iter()
    .flatten()
    {
        if until < interval.start || until > interval.end {
            return Err(StaffError::new(
                StaffErrorKind::InvalidInterval,
                "protection end must be within the assignment interval",
            ));
        }
    }
    Ok(())
}

fn ensure_non_overlapping(
    mut intervals: impl Iterator<Item = TickInterval>,
    kind: StaffErrorKind,
) -> Result<(), StaffError> {
    let mut ordered: Vec<_> = intervals.by_ref().collect();
    ordered.sort();
    if ordered.windows(2).any(|pair| pair[0].overlaps(pair[1])) {
        return Err(StaffError::new(
            kind,
            "explicit staff intervals must not overlap",
        ));
    }
    Ok(())
}

fn validate_id(kind: &str, value: &str) -> Result<(), StaffError> {
    if value.trim().is_empty() || value.trim() != value {
        return Err(StaffError::new(
            StaffErrorKind::InvalidIdentifier,
            format!("{kind} identifier must be nonempty and trimmed"),
        ));
    }
    Ok(())
}
