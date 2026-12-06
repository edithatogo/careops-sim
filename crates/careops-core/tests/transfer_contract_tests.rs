//! Test-side oracle for CC-02 transfer lifecycle and conservation.
//!
//! This fixture is deliberately not a production transfer engine. A4.2 must
//! implement domain behavior and exercise equivalent invariants against it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TransferState {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Presence {
    origin: bool,
    transport: bool,
    destination: bool,
    fallback: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Responsibility {
    origin: bool,
    destination: bool,
    fallback: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Offer,
    Reserve,
    BeginDeparture,
    Depart,
    Arrive,
    CompleteHandover,
    Reject,
    Cancel,
    Expire,
    RejectToFallback,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Resources {
    origin_occupied: bool,
    destination_reserved: bool,
    destination_occupied: bool,
    transport_claimed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TransferOracle {
    state: TransferState,
    people_created: u8,
    people_exited: u8,
    presence: Presence,
    responsibility: Responsibility,
    resources: Resources,
}

impl TransferOracle {
    fn requested() -> Self {
        Self {
            state: TransferState::Requested,
            people_created: 1,
            people_exited: 0,
            presence: Presence {
                origin: true,
                transport: false,
                destination: false,
                fallback: false,
            },
            responsibility: Responsibility {
                origin: true,
                destination: false,
                fallback: false,
            },
            resources: Resources {
                origin_occupied: true,
                destination_reserved: false,
                destination_occupied: false,
                transport_claimed: false,
            },
        }
    }

    fn apply(&mut self, event: Event) -> Result<(), &'static str> {
        let mut next = *self;
        match (self.state, event) {
            (TransferState::Requested, Event::Offer) => next.state = TransferState::Offered,
            (
                TransferState::Requested | TransferState::Offered | TransferState::Reserved,
                Event::Reject,
            ) => {
                next.state = TransferState::Rejected;
                next.resources.destination_reserved = false;
            }
            (TransferState::Offered, Event::Reserve) => {
                next.state = TransferState::Reserved;
                next.resources.destination_reserved = true;
            }
            (
                TransferState::Requested | TransferState::Offered | TransferState::Reserved,
                Event::Cancel,
            ) => {
                next.state = TransferState::Cancelled;
                next.resources.destination_reserved = false;
            }
            (
                TransferState::Requested | TransferState::Offered | TransferState::Reserved,
                Event::Expire,
            ) => {
                next.state = TransferState::Expired;
                next.resources.destination_reserved = false;
            }
            (TransferState::Reserved, Event::BeginDeparture) => {
                next.state = TransferState::Departing;
                next.resources.transport_claimed = true;
            }
            (TransferState::Departing, Event::Depart) => {
                next.state = TransferState::InTransit;
                next.presence = Presence {
                    origin: false,
                    transport: true,
                    destination: false,
                    fallback: false,
                };
            }
            (TransferState::InTransit, Event::Arrive) => {
                next.state = TransferState::Arrived;
                next.presence = Presence {
                    origin: false,
                    transport: false,
                    destination: true,
                    fallback: false,
                };
                next.resources.transport_claimed = false;
            }
            (TransferState::Arrived, Event::CompleteHandover) => {
                next.state = TransferState::HandoverComplete;
                next.responsibility = Responsibility {
                    origin: false,
                    destination: true,
                    fallback: false,
                };
                next.resources.origin_occupied = false;
                next.resources.destination_reserved = false;
                next.resources.destination_occupied = true;
            }
            (
                TransferState::Departing | TransferState::InTransit | TransferState::Arrived,
                Event::RejectToFallback,
            ) => {
                next.state = TransferState::Rejected;
                next.presence = Presence {
                    origin: false,
                    transport: false,
                    destination: false,
                    fallback: true,
                };
                next.responsibility = Responsibility {
                    origin: false,
                    destination: false,
                    fallback: true,
                };
                next.resources.origin_occupied = false;
                next.resources.destination_reserved = false;
                next.resources.transport_claimed = false;
            }
            _ => return Err("invalid transfer state transition"),
        }
        next.assert_invariants()?;
        *self = next;
        Ok(())
    }

    fn assert_invariants(&self) -> Result<(), &'static str> {
        if self.people_created != 1 || self.people_exited != 0 {
            return Err("fixture person must remain conserved during transfer");
        }
        let physical_locations = [
            self.presence.origin,
            self.presence.transport,
            self.presence.destination,
            self.presence.fallback,
        ];
        if physical_locations
            .into_iter()
            .filter(|present| *present)
            .count()
            != 1
        {
            return Err("person must occupy exactly one physical location");
        }
        let responsible_services = [
            self.responsibility.origin,
            self.responsibility.destination,
            self.responsibility.fallback,
        ];
        if responsible_services
            .into_iter()
            .filter(|responsible| *responsible)
            .count()
            != 1
        {
            return Err("exactly one service must hold clinical responsibility");
        }
        if self.resources.destination_reserved && self.resources.destination_occupied {
            return Err("destination capacity cannot be both reserved and occupied");
        }
        if self.resources.destination_occupied != (self.state == TransferState::HandoverComplete) {
            return Err("destination occupancy begins at completed handover");
        }
        let fallback_terminal = self.state == TransferState::Rejected && self.presence.fallback;
        let origin_should_be_occupied =
            self.state != TransferState::HandoverComplete && !fallback_terminal;
        if self.resources.origin_occupied != origin_should_be_occupied {
            return Err("origin occupancy is retained until handover or named fallback");
        }
        let destination_should_be_reserved = matches!(
            self.state,
            TransferState::Reserved
                | TransferState::Departing
                | TransferState::InTransit
                | TransferState::Arrived
        );
        if self.resources.destination_reserved != destination_should_be_reserved {
            return Err("destination reservation is retained until handover or terminal release");
        }
        if self.state == TransferState::HandoverComplete
            && self.responsibility
                != (Responsibility {
                    origin: false,
                    destination: true,
                    fallback: false,
                })
        {
            return Err("completed handover transfers clinical responsibility");
        }
        if self.state == TransferState::Rejected && self.presence.fallback {
            if self.responsibility
                != (Responsibility {
                    origin: false,
                    destination: false,
                    fallback: true,
                })
                || self.resources.origin_occupied
                || self.resources.destination_reserved
                || self.resources.transport_claimed
            {
                return Err(
                    "fallback rejection must transfer responsibility and release transfer claims",
                );
            }
        } else if self.state != TransferState::HandoverComplete
            && self.responsibility
                != (Responsibility {
                    origin: true,
                    destination: false,
                    fallback: false,
                })
        {
            return Err("origin retains responsibility until handover or fallback");
        }
        if self.resources.transport_claimed
            != (self.state == TransferState::Departing || self.state == TransferState::InTransit)
        {
            return Err("transport claim is held only from departure through transit");
        }
        if self.state == TransferState::Arrived && self.resources.transport_claimed {
            return Err("transport claim is released on arrival");
        }
        Ok(())
    }
}

fn apply_and_check(transfer: &mut TransferOracle, event: Event) {
    transfer.apply(event).unwrap();
    transfer.assert_invariants().unwrap();
}

#[test]
fn complete_transfer_conserves_person_and_separates_reservation_occupancy_and_responsibility() {
    let mut transfer = TransferOracle::requested();
    transfer.assert_invariants().unwrap();
    apply_and_check(&mut transfer, Event::Offer);
    apply_and_check(&mut transfer, Event::Reserve);
    assert!(transfer.resources.origin_occupied);
    assert!(transfer.resources.destination_reserved);
    assert!(!transfer.resources.destination_occupied);
    assert!(transfer.responsibility.origin);
    apply_and_check(&mut transfer, Event::BeginDeparture);
    apply_and_check(&mut transfer, Event::Depart);
    assert!(transfer.presence.transport);
    apply_and_check(&mut transfer, Event::Arrive);
    assert!(transfer.presence.destination);
    assert!(transfer.resources.origin_occupied);
    assert!(transfer.resources.destination_reserved);
    assert!(transfer.responsibility.origin);
    apply_and_check(&mut transfer, Event::CompleteHandover);
    assert_eq!(transfer.state, TransferState::HandoverComplete);
    assert!(!transfer.resources.origin_occupied);
    assert!(!transfer.resources.destination_reserved);
    assert!(transfer.resources.destination_occupied);
    assert!(transfer.responsibility.destination);
}

#[test]
fn predeparture_rejection_cancellation_and_expiry_release_reservation_but_retain_origin() {
    let mut rejected = TransferOracle::requested();
    apply_and_check(&mut rejected, Event::Offer);
    rejected.apply(Event::Reject).unwrap();
    rejected.assert_invariants().unwrap();
    assert_eq!(rejected.state, TransferState::Rejected);
    assert!(rejected.resources.origin_occupied);

    let mut rejected_reserved = TransferOracle::requested();
    apply_and_check(&mut rejected_reserved, Event::Offer);
    apply_and_check(&mut rejected_reserved, Event::Reserve);
    apply_and_check(&mut rejected_reserved, Event::Reject);
    assert_eq!(rejected_reserved.state, TransferState::Rejected);
    assert!(rejected_reserved.resources.origin_occupied);
    assert!(!rejected_reserved.resources.destination_reserved);

    let mut cancelled = TransferOracle::requested();
    apply_and_check(&mut cancelled, Event::Offer);
    apply_and_check(&mut cancelled, Event::Reserve);
    apply_and_check(&mut cancelled, Event::Cancel);
    assert_eq!(cancelled.state, TransferState::Cancelled);
    assert!(cancelled.resources.origin_occupied);
    assert!(!cancelled.resources.destination_reserved);

    let mut expired = TransferOracle::requested();
    apply_and_check(&mut expired, Event::Offer);
    apply_and_check(&mut expired, Event::Reserve);
    apply_and_check(&mut expired, Event::Expire);
    assert_eq!(expired.state, TransferState::Expired);
    assert!(expired.resources.origin_occupied);
    assert!(!expired.resources.destination_reserved);
}

#[test]
fn postdeparture_rejection_requires_a_named_fallback_and_releases_transfer_claims() {
    let mut transfer = TransferOracle::requested();
    for event in [
        Event::Offer,
        Event::Reserve,
        Event::BeginDeparture,
        Event::Depart,
    ] {
        apply_and_check(&mut transfer, event);
    }
    let before = transfer;
    assert!(transfer.apply(Event::Reject).is_err());
    assert_eq!(
        transfer, before,
        "rejection without fallback must be atomic"
    );
    apply_and_check(&mut transfer, Event::RejectToFallback);
    assert_eq!(transfer.state, TransferState::Rejected);
    assert!(transfer.presence.fallback);
    assert!(transfer.responsibility.fallback);
    assert!(!transfer.resources.origin_occupied);
    assert!(!transfer.resources.destination_reserved);
    assert!(!transfer.resources.transport_claimed);
}

#[test]
fn invalid_skips_and_terminal_reuse_are_rejected_without_state_or_resource_changes() {
    for (events, invalid) in [
        (vec![], Event::Depart),
        (vec![Event::Offer], Event::Arrive),
        (vec![Event::Offer, Event::Reserve], Event::CompleteHandover),
        (
            vec![Event::Offer, Event::Reserve, Event::BeginDeparture],
            Event::CompleteHandover,
        ),
        (
            vec![
                Event::Offer,
                Event::Reserve,
                Event::BeginDeparture,
                Event::Depart,
                Event::Arrive,
                Event::CompleteHandover,
            ],
            Event::Cancel,
        ),
    ] {
        let mut transfer = TransferOracle::requested();
        for event in events {
            apply_and_check(&mut transfer, event);
        }
        let before = transfer;
        assert!(
            transfer.apply(invalid).is_err(),
            "{invalid:?} from {:?}",
            transfer.state
        );
        assert_eq!(
            transfer, before,
            "invalid event must not mutate state or claims"
        );
        transfer.assert_invariants().unwrap();
    }
}

#[test]
fn conservation_oracles_detect_double_location_and_double_responsibility() {
    let mut transfer = TransferOracle::requested();
    transfer.presence.transport = true;
    assert_eq!(
        transfer.assert_invariants(),
        Err("person must occupy exactly one physical location")
    );

    let mut transfer = TransferOracle::requested();
    transfer.responsibility.destination = true;
    assert_eq!(
        transfer.assert_invariants(),
        Err("exactly one service must hold clinical responsibility")
    );
}
