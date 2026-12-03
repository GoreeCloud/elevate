//! Offline model of a review lifecycle. No authorization or execution.
use crate::{preview, Review};

const MAX_TICKS: u64 = 10;
const MAX_EVENTS: usize = 8;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Pending,
    Reviewed,
    Closed,
    Revoked,
    Expired,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Requested,
    Reviewed,
    Closed,
    Revoked,
    Expired,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidScope,
    InvalidDuration,
    InvalidTransition,
    ClockReversed,
    Overflow,
}

/// Synthetic review ticket, never a credential, never serialized or used for execution.
#[derive(Debug)]
pub struct ReviewModel {
    state: State,
    created: u64,
    last: u64,
    deadline: u64,
    review: Review,
    events: Vec<Event>,
}
impl ReviewModel {
    pub fn new(
        action: &str,
        host: &str,
        target: &str,
        tick: u64,
        duration: u64,
    ) -> Result<Self, Error> {
        let review = preview(action, host, target, false).review;
        if matches!(review, Review::Denied | Review::RecoveryReview) {
            return Err(Error::InvalidScope);
        }
        if !(1..=MAX_TICKS).contains(&duration) {
            return Err(Error::InvalidDuration);
        }
        let deadline = tick.checked_add(duration).ok_or(Error::Overflow)?;
        Ok(Self {
            state: State::Pending,
            created: tick,
            last: tick,
            deadline,
            review,
            events: vec![Event::Requested],
        })
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn review(&self) -> Review {
        self.review
    }
    pub fn created(&self) -> u64 {
        self.created
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    fn record(&mut self, state: State, event: Event) {
        debug_assert!(self.events.len() < MAX_EVENTS);
        self.state = state;
        self.events.push(event);
    }
    /// Fixture clock only. The expiration boundary is exclusive.
    pub fn advance(&mut self, tick: u64) -> Result<(), Error> {
        if tick < self.last {
            return Err(Error::ClockReversed);
        }
        self.last = tick;
        if tick >= self.deadline && matches!(self.state, State::Pending | State::Reviewed) {
            self.record(State::Expired, Event::Expired);
        }
        Ok(())
    }
    pub fn simulate_review(&mut self, tick: u64) -> Result<(), Error> {
        self.advance(tick)?;
        if self.state != State::Pending {
            return Err(Error::InvalidTransition);
        }
        self.record(State::Reviewed, Event::Reviewed);
        Ok(())
    }
    /// Closes the review demonstration, not a command invocation.
    pub fn close(&mut self, tick: u64) -> Result<(), Error> {
        self.advance(tick)?;
        if self.state != State::Reviewed {
            return Err(Error::InvalidTransition);
        }
        self.record(State::Closed, Event::Closed);
        Ok(())
    }
    pub fn revoke(&mut self, tick: u64) -> Result<(), Error> {
        self.advance(tick)?;
        if !matches!(self.state, State::Pending | State::Reviewed) {
            return Err(Error::InvalidTransition);
        }
        self.record(State::Revoked, Event::Revoked);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> ReviewModel {
        ReviewModel::new("restart-service", "demo-host", "demo.service", 10, 5).unwrap()
    }
    #[test]
    fn request_is_pending() {
        let m = fixture();
        assert_eq!(m.state(), State::Pending);
        assert_eq!(m.review(), Review::OwnerReview);
        assert_eq!(m.created(), 10);
        assert_eq!(m.events(), [Event::Requested]);
    }
    #[test]
    fn review_then_close() {
        let mut m = fixture();
        m.simulate_review(11).unwrap();
        m.close(12).unwrap();
        assert_eq!(m.state(), State::Closed);
        assert_eq!(
            m.events(),
            [Event::Requested, Event::Reviewed, Event::Closed]
        );
    }
    #[test]
    fn cannot_close_pending() {
        let mut m = fixture();
        assert_eq!(m.close(11), Err(Error::InvalidTransition));
        assert_eq!(m.state(), State::Pending);
    }
    #[test]
    fn cannot_review_twice() {
        let mut m = fixture();
        m.simulate_review(11).unwrap();
        assert_eq!(m.simulate_review(12), Err(Error::InvalidTransition));
    }
    #[test]
    fn terminal_states_cannot_reopen() {
        for outcome in [State::Closed, State::Revoked, State::Expired] {
            let mut m = fixture();
            match outcome {
                State::Closed => {
                    m.simulate_review(11).unwrap();
                    m.close(12).unwrap();
                }
                State::Revoked => m.revoke(11).unwrap(),
                State::Expired => m.advance(15).unwrap(),
                _ => unreachable!(),
            }
            assert_eq!(m.simulate_review(16), Err(Error::InvalidTransition));
            assert_eq!(m.close(16), Err(Error::InvalidTransition));
            assert_eq!(m.revoke(16), Err(Error::InvalidTransition));
            assert_eq!(m.state(), outcome);
        }
    }
    #[test]
    fn expiration_at_boundary() {
        let mut m = fixture();
        assert_eq!(m.simulate_review(15), Err(Error::InvalidTransition));
        assert_eq!(m.state(), State::Expired);
        assert_eq!(m.events(), [Event::Requested, Event::Expired]);
    }
    #[test]
    fn review_can_expire() {
        let mut m = fixture();
        m.simulate_review(14).unwrap();
        assert_eq!(m.close(15), Err(Error::InvalidTransition));
        assert_eq!(m.state(), State::Expired);
    }
    #[test]
    fn revoke_pending() {
        let mut m = fixture();
        m.revoke(11).unwrap();
        assert_eq!(m.state(), State::Revoked);
    }
    #[test]
    fn revoke_reviewed() {
        let mut m = fixture();
        m.simulate_review(11).unwrap();
        m.revoke(12).unwrap();
        assert_eq!(
            m.events(),
            [Event::Requested, Event::Reviewed, Event::Revoked]
        );
    }
    #[test]
    fn backward_clock_denied() {
        let mut m = fixture();
        m.advance(12).unwrap();
        assert_eq!(m.simulate_review(11), Err(Error::ClockReversed));
        assert_eq!(m.state(), State::Pending);
    }
    #[test]
    fn invalid_duration() {
        for d in [0, 11, u64::MAX] {
            assert_eq!(
                ReviewModel::new("diagnose", "demo-host", "demo-health", 0, d).unwrap_err(),
                Error::InvalidDuration
            );
        }
    }
    #[test]
    fn overflow_denied() {
        assert_eq!(
            ReviewModel::new("diagnose", "demo-host", "demo-health", u64::MAX, 1).unwrap_err(),
            Error::Overflow
        );
    }
    #[test]
    fn unknown_scope_denied() {
        assert_eq!(
            ReviewModel::new("diagnose", "real-host", "demo-health", 0, 5).unwrap_err(),
            Error::InvalidScope
        );
    }
    #[test]
    fn recovery_excluded() {
        assert_eq!(
            ReviewModel::new("recovery", "demo-host", "demo-recovery", 0, 5).unwrap_err(),
            Error::InvalidScope
        );
    }
    #[test]
    fn audit_bounded_under_repetition() {
        let mut m = fixture();
        m.revoke(11).unwrap();
        for _ in 0..1000 {
            assert!(m.revoke(12).is_err());
        }
        assert_eq!(m.events().len(), 2);
    }
}
