//! Bounded progression/service event contracts for generic birthing scenarios.
//!
//! The crate supplies no rates, clinical stages, acuity transitions, targets, or
//! profile defaults. Callers provide those inputs. It keeps patient-process and
//! service state independent while using CareOps Core event ordering and named
//! random streams.

use std::collections::HashMap;

use careops_core::pathway::{HazardRate, PathwayRngStreams, ScheduledEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Progression,
    Intervention,
    Deterioration,
}

impl EventKind {
    pub fn draw_owner(self) -> DrawOwner {
        match self {
            Self::Progression | Self::Deterioration => DrawOwner::Progression,
            Self::Intervention => DrawOwner::Service,
        }
    }

    fn record(self, patient: &mut PatientState) -> Result<(), ProgressionError> {
        let counter = match self {
            Self::Progression => &mut patient.progression_events,
            Self::Intervention => &mut patient.interventions,
            Self::Deterioration => &mut patient.deterioration_events,
        };
        *counter = counter
            .checked_add(1)
            .ok_or(ProgressionError::CounterOverflow)?;
        patient.generation = patient
            .generation
            .checked_add(1)
            .ok_or(ProgressionError::EventIdOverflow)?;
        patient.last_event = Some(self);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawOwner {
    Progression,
    Service,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceState {
    Waiting,
    Transit,
    ReceivingCare,
    Complete,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatientState {
    pub patient_id: u64,
    pub generation: u32,
    pub progression_events: u32,
    pub interventions: u32,
    pub deterioration_events: u32,
    pub last_event: Option<EventKind>,
}

impl PatientState {
    pub fn new(patient_id: u64) -> Self {
        Self {
            patient_id,
            generation: 0,
            progression_events: 0,
            interventions: 0,
            deterioration_events: 0,
            last_event: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeState {
    pub patient: PatientState,
    pub service: ServiceState,
    pub now_tick: u64,
    /// Independently scheduled service event, preserved across patient events.
    pub service_deadline_tick: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompetingCandidate {
    pub scheduled: ScheduledEvent,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowOutcome {
    pub episode: EpisodeState,
    pub now_tick: u64,
    pub winner: Option<CompetingCandidate>,
    pub stale_event_ids: Vec<u64>,
    pub censored: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrajectoryStopReason {
    HorizonCensored,
    WindowBudgetExhausted,
    InputWindowsExhausted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundedTrajectory {
    pub windows: Vec<WindowOutcome>,
    pub final_episode: EpisodeState,
    pub stop_reason: TrajectoryStopReason,
}

/// Policy-visible state contains only currently observed values. It deliberately
/// excludes service deadlines, event candidates, hazard clocks and thresholds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyObservation {
    pub patient_id: u64,
    pub generation: u32,
    pub now_tick: u64,
    pub progression_events: u32,
    pub interventions: u32,
    pub deterioration_events: u32,
    pub last_event: Option<EventKind>,
    pub service: ServiceState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyDecision<D> {
    pub observation: PolicyObservation,
    pub decision: D,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgressionError {
    WrongPatient,
    InvalidRate,
    InvalidThreshold,
    TimeWentBackwards,
    EventIdOverflow,
    DuplicateEventId,
    CounterOverflow,
    FutureGeneration,
    TimeOverflow,
}

/// Execute one competing-event window. Candidates at the horizon are eligible;
/// equal-time ordering is the existing Core tuple (tick, priority, event ID,
/// patient ID). A delivered event advances the patient generation, making every
/// pre-existing sibling candidate stale. Service state changes only through an
/// explicit service owner operation outside this patient-event reducer.
pub fn resolve_competing_window(
    mut episode: EpisodeState,
    mut candidates: Vec<CompetingCandidate>,
    horizon_tick: u64,
) -> Result<WindowOutcome, ProgressionError> {
    if horizon_tick < episode.now_tick {
        return Err(ProgressionError::TimeWentBackwards);
    }
    if candidates
        .iter()
        .any(|candidate| candidate.scheduled.patient_id != episode.patient.patient_id)
    {
        return Err(ProgressionError::WrongPatient);
    }
    let mut ids = candidates
        .iter()
        .map(|candidate| candidate.scheduled.event_id)
        .collect::<Vec<_>>();
    ids.sort_unstable();
    if ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(ProgressionError::DuplicateEventId);
    }

    if candidates
        .iter()
        .any(|candidate| candidate.scheduled.generation > episode.patient.generation)
    {
        return Err(ProgressionError::FutureGeneration);
    }
    if candidates.iter().any(|candidate| {
        candidate.scheduled.generation == episode.patient.generation
            && candidate.scheduled.tick < episode.now_tick
    }) {
        return Err(ProgressionError::TimeWentBackwards);
    }
    candidates.sort_by(|left, right| left.scheduled.cmp(&right.scheduled));
    let winner_index = candidates.iter().position(|candidate| {
        candidate.scheduled.tick <= horizon_tick
            && candidate
                .scheduled
                .validate_execution(episode.patient.generation)
                .is_ok()
    });

    let mut stale_event_ids = Vec::new();
    if let Some(index) = winner_index {
        let winner = candidates[index].clone();
        let now_tick = winner.scheduled.tick;
        winner.kind.record(&mut episode.patient)?;
        episode.now_tick = now_tick;
        for (candidate_index, candidate) in candidates.iter().enumerate() {
            if candidate_index != index {
                stale_event_ids.push(candidate.scheduled.event_id);
            }
        }
        stale_event_ids.sort_unstable();
        Ok(WindowOutcome {
            episode,
            now_tick,
            winner: Some(winner),
            stale_event_ids,
            censored: false,
        })
    } else {
        stale_event_ids.extend(
            candidates
                .iter()
                .filter(|candidate| {
                    candidate
                        .scheduled
                        .validate_execution(episode.patient.generation)
                        .is_err()
                })
                .map(|candidate| candidate.scheduled.event_id),
        );
        stale_event_ids.sort_unstable();
        stale_event_ids.dedup();
        episode.now_tick = horizon_tick;
        Ok(WindowOutcome {
            episode,
            now_tick: horizon_tick,
            winner: None,
            stale_event_ids,
            censored: true,
        })
    }
}

/// Resolve a bounded series of competing-event windows. Each accepted event
/// advances patient generation/time; the caller supplies the next window with
/// newly scheduled candidates for that generation. No unbounded rescheduling is
/// performed implicitly.
pub fn run_bounded_trajectory(
    initial: EpisodeState,
    candidate_windows: Vec<Vec<CompetingCandidate>>,
    horizon_tick: u64,
    window_budget: usize,
) -> Result<BoundedTrajectory, ProgressionError> {
    if horizon_tick < initial.now_tick {
        return Err(ProgressionError::TimeWentBackwards);
    }
    let available_windows = candidate_windows.len();
    let windows_to_run = available_windows.min(window_budget);
    let mut episode = initial;
    let mut outcomes = Vec::with_capacity(windows_to_run);

    for candidates in candidate_windows.into_iter().take(windows_to_run) {
        let outcome = resolve_competing_window(episode, candidates, horizon_tick)?;
        let censored = outcome.censored;
        episode = outcome.episode.clone();
        outcomes.push(outcome);
        if censored {
            return Ok(BoundedTrajectory {
                windows: outcomes,
                final_episode: episode,
                stop_reason: TrajectoryStopReason::HorizonCensored,
            });
        }
    }

    let stop_reason = if window_budget <= available_windows {
        TrajectoryStopReason::WindowBudgetExhausted
    } else {
        TrajectoryStopReason::InputWindowsExhausted
    };
    Ok(BoundedTrajectory {
        windows: outcomes,
        final_episode: episode,
        stop_reason,
    })
}

/// Project the current episode into the policy-facing observation contract.
pub fn observed_state(episode: &EpisodeState) -> PolicyObservation {
    PolicyObservation {
        patient_id: episode.patient.patient_id,
        generation: episode.patient.generation,
        now_tick: episode.now_tick,
        progression_events: episode.patient.progression_events,
        interventions: episode.patient.interventions,
        deterioration_events: episode.patient.deterioration_events,
        last_event: episode.patient.last_event,
        service: episode.service,
    }
}

/// Evaluate a policy using only the current observation value.
pub fn evaluate_observation<D>(
    episode: &EpisodeState,
    policy: impl FnOnce(&PolicyObservation) -> D,
) -> PolicyDecision<D> {
    let observation = observed_state(episode);
    let decision = policy(&observation);
    PolicyDecision {
        observation,
        decision,
    }
}

/// A single cause's residual integrated-hazard budget. The threshold is in
/// cumulative-hazard units and the rate is per integer simulation tick. Due
/// ticks use `ceil(remaining_threshold / rate)`. Updating covariates subtracts
/// hazard accumulated under the old rate and reschedules the residual budget
/// under the new rate without drawing again.
#[derive(Clone, Debug, PartialEq)]
pub struct HazardClock {
    pub cause_id: String,
    pub kind: EventKind,
    pub priority: u8,
    pub patient_id: u64,
    pub generation: u32,
    threshold_remaining: f64,
    effective_rate: f64,
    last_update_tick: u64,
    next_event_tick: Option<u64>,
    next_event_id: u64,
}

impl HazardClock {
    #[expect(
        clippy::too_many_arguments,
        reason = "Retain the original hazard-clock constructor used by existing trajectories"
    )]
    pub fn new(
        cause_id: impl Into<String>,
        kind: EventKind,
        priority: u8,
        patient_id: u64,
        generation: u32,
        threshold: f64,
        rate: f64,
        start_tick: u64,
        event_id: u64,
    ) -> Result<Self, ProgressionError> {
        validate_value(threshold, ProgressionError::InvalidThreshold)?;
        validate_value(rate, ProgressionError::InvalidRate)?;
        let mut clock = Self {
            cause_id: cause_id.into(),
            kind,
            priority,
            patient_id,
            generation,
            threshold_remaining: threshold,
            effective_rate: rate,
            last_update_tick: start_tick,
            next_event_tick: None,
            next_event_id: event_id,
        };
        clock.recompute_due_tick(start_tick)?;
        Ok(clock)
    }

    pub fn next_event_tick(&self) -> Option<u64> {
        self.next_event_tick
    }

    pub fn residual_threshold_at(&self, tick: u64) -> Result<f64, ProgressionError> {
        if tick < self.last_update_tick {
            return Err(ProgressionError::TimeWentBackwards);
        }
        let accrued = self.effective_rate * (tick - self.last_update_tick) as f64;
        Ok((self.threshold_remaining - accrued).max(0.0))
    }

    pub fn update_covariates(
        &mut self,
        tick: u64,
        hazard: &HazardRate,
        covariates: &HashMap<String, f64>,
    ) -> Result<(), ProgressionError> {
        let remaining = self.residual_threshold_at(tick)?;
        if hazard.cause_id != self.cause_id {
            return Err(ProgressionError::InvalidRate);
        }
        let new_rate = effective_cause_rate(hazard, covariates)?;
        if self.next_event_tick.is_some_and(|due| due <= tick) {
            return Err(ProgressionError::TimeWentBackwards);
        }
        let next_generation = self
            .generation
            .checked_add(1)
            .ok_or(ProgressionError::EventIdOverflow)?;
        let next_event_id = self
            .next_event_id
            .checked_add(1)
            .ok_or(ProgressionError::EventIdOverflow)?;
        let next_tick = scheduled_tick(tick, remaining, new_rate)?;

        self.threshold_remaining = remaining;
        self.effective_rate = new_rate;
        self.last_update_tick = tick;
        self.generation = next_generation;
        self.next_event_id = next_event_id;
        self.next_event_tick = next_tick;
        Ok(())
    }

    pub fn candidate(&self) -> Option<CompetingCandidate> {
        self.next_event_tick.map(|tick| CompetingCandidate {
            scheduled: ScheduledEvent {
                event_id: self.next_event_id,
                tick,
                priority: self.priority,
                patient_id: self.patient_id,
                generation: self.generation,
                description: self.cause_id.clone(),
            },
            kind: self.kind,
        })
    }

    fn recompute_due_tick(&mut self, from_tick: u64) -> Result<(), ProgressionError> {
        self.next_event_tick =
            scheduled_tick(from_tick, self.threshold_remaining, self.effective_rate)?;
        Ok(())
    }
}

/// Compute a cause rate from the caller's declared model and observed covariates.
/// The caller must supply a base rate in inverse simulation ticks.
pub fn effective_cause_rate(
    hazard: &HazardRate,
    covariates: &HashMap<String, f64>,
) -> Result<f64, ProgressionError> {
    if !hazard.base_rate.is_finite() || hazard.base_rate < 0.0 {
        return Err(ProgressionError::InvalidRate);
    }
    if hazard
        .covariate_coefficients
        .values()
        .any(|value| !value.is_finite())
        || covariates.values().any(|value| !value.is_finite())
    {
        return Err(ProgressionError::InvalidRate);
    }
    let rate = hazard.evaluate(covariates);
    if !rate.is_finite() || rate < 0.0 {
        return Err(ProgressionError::InvalidRate);
    }
    Ok(rate)
}

/// Draw a unit-exponential threshold from the stream owned by the event kind.
pub fn draw_hazard_threshold(kind: EventKind, streams: &mut PathwayRngStreams) -> f64 {
    match kind.draw_owner() {
        DrawOwner::Progression => streams.progression_stream.next_exponential(1.0),
        DrawOwner::Service => streams.service_stream.next_exponential(1.0),
    }
}

fn validate_value(value: f64, error: ProgressionError) -> Result<(), ProgressionError> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(error)
    }
}

fn scheduled_tick(
    from_tick: u64,
    threshold_remaining: f64,
    rate: f64,
) -> Result<Option<u64>, ProgressionError> {
    if rate == 0.0 {
        return Ok(None);
    }
    let delay = (threshold_remaining / rate).ceil();
    if !delay.is_finite() || delay > u64::MAX as f64 {
        return Err(ProgressionError::TimeOverflow);
    }
    let delay = delay as u64;
    from_tick
        .checked_add(delay)
        .map(Some)
        .ok_or(ProgressionError::TimeOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covariate_update_conserves_residual_integrated_hazard_and_reschedules_clock() {
        let mut hazard = HazardRate::new("progression", 2.0);
        hazard
            .covariate_coefficients
            .insert("factor".into(), std::f64::consts::LN_2);
        let mut covariates = HashMap::from([("factor".into(), 0.0)]);
        let mut clock = HazardClock::new(
            "progression",
            EventKind::Progression,
            1,
            7,
            0,
            6.0,
            2.0,
            0,
            10,
        )
        .unwrap();
        assert_eq!(clock.next_event_tick(), Some(3));
        covariates.insert("factor".into(), 1.0);
        clock.update_covariates(1, &hazard, &covariates).unwrap();
        assert_eq!(clock.residual_threshold_at(1).unwrap(), 4.0);
        assert_eq!(clock.next_event_tick(), Some(2));
        assert_eq!(clock.candidate().unwrap().scheduled.generation, 1);
        assert_eq!(clock.candidate().unwrap().scheduled.event_id, 11);
    }

    #[test]
    fn zero_rate_has_no_due_event_until_caller_supplies_positive_rate() {
        let clock = HazardClock::new(
            "deterioration",
            EventKind::Deterioration,
            1,
            7,
            0,
            1.0,
            0.0,
            0,
            2,
        )
        .unwrap();
        assert_eq!(clock.next_event_tick(), None);
        assert!(clock.candidate().is_none());
    }

    #[test]
    fn event_kind_selects_explicit_named_draw_owner() {
        assert_eq!(EventKind::Progression.draw_owner(), DrawOwner::Progression);
        assert_eq!(
            EventKind::Deterioration.draw_owner(),
            DrawOwner::Progression
        );
        assert_eq!(EventKind::Intervention.draw_owner(), DrawOwner::Service);
    }

    #[test]
    fn invalid_thresholds_and_rates_fail_closed() {
        assert_eq!(
            HazardClock::new("bad", EventKind::Progression, 1, 1, 0, f64::NAN, 1.0, 0, 1,)
                .unwrap_err(),
            ProgressionError::InvalidThreshold
        );
        assert_eq!(
            HazardClock::new(
                "bad",
                EventKind::Progression,
                1,
                1,
                0,
                1.0,
                f64::INFINITY,
                0,
                1,
            )
            .unwrap_err(),
            ProgressionError::InvalidRate
        );
    }
}
