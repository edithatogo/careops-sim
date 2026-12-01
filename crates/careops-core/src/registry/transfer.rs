//! Versioned, in-process transfer envelope application for a single scheduler.
//!
//! This module provides synthetic logical idempotency and snapshot/restore. It
//! does not provide network exactly-once delivery or clinical policy.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TRANSFER_ENVELOPE_VERSION: u16 = 1;
pub const TRANSFER_SNAPSHOT_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferEnvelope {
    pub schema_version: u16,
    pub operation_id: String,
    pub message_id: String,
    pub sequence: u64,
    pub tick: u64,
    pub event: TransferEvent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransferEvent {
    Request {
        person_id: String,
        episode_id: String,
        origin_id: String,
        destination_id: String,
        fallback_service_id: Option<String>,
    },
    Offer,
    Reserve {
        expires_at: u64,
    },
    BeginDeparture,
    Depart,
    Arrive {
        fallback_service_id: Option<String>,
    },
    Handover,
    Reject {
        fallback_service_id: Option<String>,
    },
    Cancel,
    Expire {
        fallback_service_id: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferState {
    Requested,
    Offered,
    Reserved,
    Departing,
    InTransit,
    Arrived,
    HandoverComplete,
    Rejected,
    Cancelled,
    Expired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferLocation {
    Origin,
    Transport,
    Destination,
    Fallback,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferRecord {
    pub operation_id: String,
    pub person_id: String,
    pub episode_id: String,
    pub origin_id: String,
    pub destination_id: String,
    pub fallback_service_id: Option<String>,
    pub state: TransferState,
    pub location: TransferLocation,
    pub accountable_service_id: String,
    pub origin_occupied: bool,
    pub destination_reserved: bool,
    pub destination_occupied: bool,
    pub transport_claimed: bool,
    pub reservation_expires_at: Option<u64>,
    last_sequence: u64,
    last_tick: u64,
    applied_messages: BTreeMap<String, TransferEnvelope>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferBookSnapshot {
    pub schema_version: u16,
    records: BTreeMap<String, TransferRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyOutcome {
    Applied(TransferState),
    Duplicate(TransferState),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransferError {
    UnsupportedEnvelopeVersion(u16),
    UnsupportedSnapshotVersion(u16),
    EmptyIdentifier(&'static str),
    OperationAlreadyExists(String),
    OperationNotFound(String),
    RequestRequired,
    DuplicateMessageConflict(String),
    OutOfOrder {
        expected: u64,
        received: u64,
    },
    TickRegression {
        last: u64,
        received: u64,
    },
    InvalidTransition {
        state: TransferState,
        event: &'static str,
    },
    MissingFallback,
    InvalidReservationDeadline,
    ExpiryBeforeDeadline,
    InvalidSnapshot(&'static str),
    SnapshotCodec(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransferBook {
    records: BTreeMap<String, TransferRecord>,
}

impl TransferRecord {
    pub fn last_sequence(&self) -> u64 {
        self.last_sequence
    }

    pub fn last_tick(&self) -> u64 {
        self.last_tick
    }

    pub fn applied_message_count(&self) -> usize {
        self.applied_messages.len()
    }

    fn apply_event(&mut self, envelope: &TransferEnvelope) -> Result<(), TransferError> {
        use TransferEvent as E;
        use TransferState as S;

        if matches!(envelope.event, E::Expire { .. })
            && self
                .reservation_expires_at
                .is_some_and(|deadline| envelope.tick < deadline)
        {
            return Err(TransferError::ExpiryBeforeDeadline);
        }
        if self
            .reservation_expires_at
            .is_some_and(|deadline| envelope.tick >= deadline)
        {
            match self.state {
                S::Reserved | S::Departing => {
                    self.state = S::Expired;
                    self.location = TransferLocation::Origin;
                    self.accountable_service_id.clone_from(&self.origin_id);
                    self.origin_occupied = true;
                    self.destination_reserved = false;
                    self.transport_claimed = false;
                    self.reservation_expires_at = None;
                }
                S::InTransit | S::Arrived => {
                    let fallback = match &envelope.event {
                        E::Arrive {
                            fallback_service_id,
                        }
                        | E::Expire {
                            fallback_service_id,
                        }
                        | E::Reject {
                            fallback_service_id,
                        } => fallback_service_id.as_deref(),
                        _ => None,
                    };
                    self.expire_to_fallback(fallback)?;
                }
                _ => {}
            }
            return self
                .check_invariants()
                .map_err(TransferError::InvalidSnapshot);
        }

        match (&self.state, &envelope.event) {
            (S::Requested, E::Offer) => self.state = S::Offered,
            (S::Offered, E::Reserve { expires_at }) => {
                if *expires_at <= envelope.tick {
                    return Err(TransferError::InvalidReservationDeadline);
                }
                self.state = S::Reserved;
                self.destination_reserved = true;
                self.reservation_expires_at = Some(*expires_at);
            }
            (S::Requested | S::Offered | S::Reserved, E::Reject { .. }) => {
                self.state = S::Rejected;
                self.destination_reserved = false;
                self.reservation_expires_at = None;
            }
            (S::Requested | S::Offered | S::Reserved, E::Cancel) => {
                self.state = S::Cancelled;
                self.destination_reserved = false;
                self.reservation_expires_at = None;
            }
            (S::Requested | S::Offered | S::Reserved, E::Expire { .. }) => {
                self.state = S::Expired;
                self.destination_reserved = false;
                self.reservation_expires_at = None;
            }
            (S::Reserved, E::BeginDeparture) => {
                self.state = S::Departing;
                self.transport_claimed = true;
            }
            (S::Departing, E::Depart) => {
                self.state = S::InTransit;
                self.location = TransferLocation::Transport;
            }
            (
                S::InTransit,
                E::Arrive {
                    fallback_service_id,
                },
            ) => {
                let deadline =
                    self.reservation_expires_at
                        .ok_or(TransferError::InvalidSnapshot(
                            "reserved transfer has no deadline",
                        ))?;
                if envelope.tick >= deadline {
                    self.expire_to_fallback(fallback_service_id.as_deref())?;
                } else {
                    self.state = S::Arrived;
                    self.location = TransferLocation::Destination;
                    self.transport_claimed = false;
                }
            }
            (S::Arrived, E::Handover) => {
                self.state = S::HandoverComplete;
                self.accountable_service_id.clone_from(&self.destination_id);
                self.origin_occupied = false;
                self.destination_reserved = false;
                self.destination_occupied = true;
                self.reservation_expires_at = None;
            }
            (
                S::Departing | S::InTransit | S::Arrived,
                E::Reject {
                    fallback_service_id,
                },
            ) => {
                self.reject_to_fallback(fallback_service_id.as_deref())?;
            }
            (
                S::Departing | S::InTransit | S::Arrived,
                E::Expire {
                    fallback_service_id,
                },
            ) => {
                self.expire_to_fallback(fallback_service_id.as_deref())?;
            }
            _ => {
                return Err(TransferError::InvalidTransition {
                    state: self.state,
                    event: envelope.event.name(),
                });
            }
        }
        self.check_invariants()
            .map_err(TransferError::InvalidSnapshot)
    }

    fn reject_to_fallback(&mut self, override_id: Option<&str>) -> Result<(), TransferError> {
        let fallback = override_id
            .map(str::to_owned)
            .or_else(|| self.fallback_service_id.clone())
            .filter(|id| !id.trim().is_empty())
            .ok_or(TransferError::MissingFallback)?;
        self.fallback_service_id = Some(fallback.clone());
        self.state = TransferState::Rejected;
        self.location = TransferLocation::Fallback;
        self.accountable_service_id = fallback;
        self.origin_occupied = false;
        self.destination_reserved = false;
        self.transport_claimed = false;
        self.reservation_expires_at = None;
        Ok(())
    }

    fn expire_to_fallback(&mut self, override_id: Option<&str>) -> Result<(), TransferError> {
        let fallback = override_id
            .map(str::to_owned)
            .or_else(|| self.fallback_service_id.clone())
            .filter(|id| !id.trim().is_empty())
            .ok_or(TransferError::MissingFallback)?;
        self.fallback_service_id = Some(fallback.clone());
        self.state = TransferState::Expired;
        self.location = TransferLocation::Fallback;
        self.accountable_service_id = fallback;
        self.origin_occupied = false;
        self.destination_reserved = false;
        self.transport_claimed = false;
        self.reservation_expires_at = None;
        Ok(())
    }

    fn check_invariants(&self) -> Result<(), &'static str> {
        if self.operation_id.trim().is_empty()
            || self.person_id.trim().is_empty()
            || self.episode_id.trim().is_empty()
            || self.origin_id.trim().is_empty()
            || self.destination_id.trim().is_empty()
            || self.accountable_service_id.trim().is_empty()
        {
            return Err("record contains an empty required identifier");
        }
        let exactly_one_location = match self.location {
            TransferLocation::Origin
            | TransferLocation::Transport
            | TransferLocation::Destination
            | TransferLocation::Fallback => true,
        };
        if !exactly_one_location {
            return Err("person must occupy exactly one physical location");
        }
        let expected_accountable = match self.location {
            TransferLocation::Origin | TransferLocation::Transport => &self.origin_id,
            TransferLocation::Destination if self.state == TransferState::HandoverComplete => {
                &self.destination_id
            }
            TransferLocation::Destination => &self.origin_id,
            TransferLocation::Fallback => self
                .fallback_service_id
                .as_ref()
                .ok_or("fallback location lacks named service")?,
        };
        if &self.accountable_service_id != expected_accountable {
            return Err("accountable service does not match the lifecycle owner");
        }
        if self.destination_reserved && self.destination_occupied {
            return Err("destination cannot be reserved and occupied at once");
        }
        if self.destination_occupied != (self.state == TransferState::HandoverComplete) {
            return Err("destination occupation changes only at handover");
        }
        let expected_location = match self.state {
            TransferState::Requested
            | TransferState::Offered
            | TransferState::Reserved
            | TransferState::Departing
            | TransferState::Cancelled => TransferLocation::Origin,
            TransferState::InTransit => TransferLocation::Transport,
            TransferState::Arrived | TransferState::HandoverComplete => {
                TransferLocation::Destination
            }
            TransferState::Rejected | TransferState::Expired => {
                if !self.origin_occupied {
                    TransferLocation::Fallback
                } else {
                    TransferLocation::Origin
                }
            }
        };
        if self.location != expected_location {
            return Err("physical location does not match transfer state");
        }
        let in_fallback = self.location == TransferLocation::Fallback;
        let origin_should_be_occupied =
            self.state != TransferState::HandoverComplete && !in_fallback;
        if self.origin_occupied != origin_should_be_occupied {
            return Err("origin occupancy must remain until handover or fallback");
        }
        let should_be_reserved = matches!(
            self.state,
            TransferState::Reserved
                | TransferState::Departing
                | TransferState::InTransit
                | TransferState::Arrived
        );
        if self.destination_reserved != should_be_reserved {
            return Err("destination reservation does not match transfer state");
        }
        let should_hold_transport =
            self.state == TransferState::Departing || self.state == TransferState::InTransit;
        if self.transport_claimed != should_hold_transport {
            return Err("transport claim does not match transfer state");
        }
        if should_be_reserved != self.reservation_expires_at.is_some() {
            return Err("reservation deadline does not match reservation lifecycle");
        }
        if self.last_sequence == 0 || self.applied_messages.is_empty() {
            return Err("record must retain its applied request envelope");
        }
        Ok(())
    }
}

impl TransferEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Request { .. } => "request",
            Self::Offer => "offer",
            Self::Reserve { .. } => "reserve",
            Self::BeginDeparture => "begin_departure",
            Self::Depart => "depart",
            Self::Arrive { .. } => "arrive",
            Self::Handover => "handover",
            Self::Reject { .. } => "reject",
            Self::Cancel => "cancel",
            Self::Expire { .. } => "expire",
        }
    }
}

impl TransferBook {
    pub fn apply(&mut self, envelope: TransferEnvelope) -> Result<ApplyOutcome, TransferError> {
        if envelope.schema_version != TRANSFER_ENVELOPE_VERSION {
            return Err(TransferError::UnsupportedEnvelopeVersion(
                envelope.schema_version,
            ));
        }
        validate_id(&envelope.operation_id, "operation_id")?;
        validate_id(&envelope.message_id, "message_id")?;

        if let Some(current) = self.records.get(&envelope.operation_id) {
            if let Some(previous) = current.applied_messages.get(&envelope.message_id) {
                return if previous == &envelope {
                    Ok(ApplyOutcome::Duplicate(current.state))
                } else {
                    Err(TransferError::DuplicateMessageConflict(envelope.message_id))
                };
            }
            let expected = current.last_sequence + 1;
            if envelope.sequence != expected {
                return Err(TransferError::OutOfOrder {
                    expected,
                    received: envelope.sequence,
                });
            }
            if envelope.tick < current.last_tick {
                return Err(TransferError::TickRegression {
                    last: current.last_tick,
                    received: envelope.tick,
                });
            }
            let mut next = current.clone();
            next.apply_event(&envelope)?;
            next.last_sequence = envelope.sequence;
            next.last_tick = envelope.tick;
            next.applied_messages
                .insert(envelope.message_id.clone(), envelope);
            next.check_invariants()
                .map_err(TransferError::InvalidSnapshot)?;
            let state = next.state;
            self.records.insert(next.operation_id.clone(), next);
            Ok(ApplyOutcome::Applied(state))
        } else {
            if envelope.sequence != 1 {
                return Err(TransferError::OutOfOrder {
                    expected: 1,
                    received: envelope.sequence,
                });
            }
            let TransferEvent::Request {
                person_id,
                episode_id,
                origin_id,
                destination_id,
                fallback_service_id,
            } = &envelope.event
            else {
                return Err(TransferError::RequestRequired);
            };
            for (id, name) in [
                (person_id, "person_id"),
                (episode_id, "episode_id"),
                (origin_id, "origin_id"),
                (destination_id, "destination_id"),
            ] {
                validate_id(id, name)?;
            }
            if fallback_service_id
                .as_deref()
                .is_some_and(|id| id.trim().is_empty())
            {
                return Err(TransferError::EmptyIdentifier("fallback_service_id"));
            }
            let mut applied_messages = BTreeMap::new();
            applied_messages.insert(envelope.message_id.clone(), envelope.clone());
            let record = TransferRecord {
                operation_id: envelope.operation_id.clone(),
                person_id: person_id.clone(),
                episode_id: episode_id.clone(),
                origin_id: origin_id.clone(),
                destination_id: destination_id.clone(),
                fallback_service_id: fallback_service_id.clone(),
                state: TransferState::Requested,
                location: TransferLocation::Origin,
                accountable_service_id: origin_id.clone(),
                origin_occupied: true,
                destination_reserved: false,
                destination_occupied: false,
                transport_claimed: false,
                reservation_expires_at: None,
                last_sequence: 1,
                last_tick: envelope.tick,
                applied_messages,
            };
            record
                .check_invariants()
                .map_err(TransferError::InvalidSnapshot)?;
            self.records.insert(record.operation_id.clone(), record);
            Ok(ApplyOutcome::Applied(TransferState::Requested))
        }
    }

    pub fn record(&self, operation_id: &str) -> Option<&TransferRecord> {
        self.records.get(operation_id)
    }

    pub fn snapshot(&self) -> TransferBookSnapshot {
        TransferBookSnapshot {
            schema_version: TRANSFER_SNAPSHOT_VERSION,
            records: self.records.clone(),
        }
    }

    pub fn restore(snapshot: TransferBookSnapshot) -> Result<Self, TransferError> {
        if snapshot.schema_version != TRANSFER_SNAPSHOT_VERSION {
            return Err(TransferError::UnsupportedSnapshotVersion(
                snapshot.schema_version,
            ));
        }
        let mut replayed = TransferBook::default();
        for (operation_id, record) in &snapshot.records {
            if operation_id != &record.operation_id {
                return Err(TransferError::InvalidSnapshot(
                    "record key differs from operation ID",
                ));
            }
            let mut history: Vec<_> = record.applied_messages.values().cloned().collect();
            history.sort_by_key(|envelope| envelope.sequence);
            for envelope in history {
                replayed.apply(envelope).map_err(|_| {
                    TransferError::InvalidSnapshot("applied message history cannot be replayed")
                })?;
            }
            if replayed.records.get(operation_id) != Some(record) {
                return Err(TransferError::InvalidSnapshot(
                    "record differs from replayed applied-message history",
                ));
            }
        }
        Ok(replayed)
    }

    pub fn to_json(&self) -> Result<Vec<u8>, TransferError> {
        serde_json::to_vec(&self.snapshot())
            .map_err(|e| TransferError::SnapshotCodec(e.to_string()))
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, TransferError> {
        let snapshot: TransferBookSnapshot = serde_json::from_slice(bytes)
            .map_err(|e| TransferError::SnapshotCodec(e.to_string()))?;
        Self::restore(snapshot)
    }
}

fn validate_id(value: &str, name: &'static str) -> Result<(), TransferError> {
    if value.trim().is_empty() {
        Err(TransferError::EmptyIdentifier(name))
    } else {
        Ok(())
    }
}
