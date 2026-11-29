//! The board's meetings (the `agenda` module), behind `ReadBoard` and `RunBoard`.

use domain::{
    Source,
    acta::ActaNumber,
    activity::{Activities, ActivityError, ActivityEvent, Recorded},
    agenda::{AgendaError, ItemId, Meeting, MeetingDetails, MeetingId, MeetingState, NewMeeting, NewPoint},
    setup::VotingBody,
};

use super::{ApiError, Can, ReadBoard, RunBoard};
use crate::store::{Refused, Store};

impl Can<ReadBoard> {
    /// Newest first.
    pub async fn meetings(&self) -> Result<Vec<Meeting>, ApiError> {
        Ok(self.app.store.meetings().await?)
    }

    pub async fn meeting(&self, id: MeetingId) -> Result<Meeting, ApiError> {
        load(&self.app.store, id).await
    }
}

impl Can<RunBoard> {
    /// A draft whose sections are the board agenda of this request's setup.
    pub async fn create_meeting(&self, new: &NewMeeting) -> Result<Meeting, ApiError> {
        new.validate()?;
        let id = self.app.store.create_meeting(new, &self.setup.catalog().board_agenda).await?;
        load(&self.app.store, id).await
    }

    /// The number the meeting has, or the one Convocar offers it.
    pub async fn offered_number(&self, id: MeetingId) -> Result<ActaNumber, ApiError> {
        let meeting = load(&self.app.store, id).await?;
        match meeting.number {
            Some(number) => Ok(number),
            None => next_number(&self.app.store, &meeting).await,
        }
    }

    /// Draft to called, called to held. Calling gives the meeting the
    /// offered acta number, or `number` when whoever calls it writes
    /// another, which is recorded. 409 when another request moved it first.
    pub async fn advance(&self, id: MeetingId, number: Option<u32>) -> Result<Meeting, ApiError> {
        let store = &self.app.store;
        let meeting = load(store, id).await?;
        let next = meeting.next_state()?;
        let moved = if meeting.state == MeetingState::Draft {
            let offered = next_number(store, &meeting).await?;
            let number = written(offered, number)?;
            store.call_meeting(meeting.id, number, offered, self.acting_by(|may| may.run_board)).await?
        } else {
            store.set_state(meeting.id, meeting.state, next).await?
        };
        if !moved {
            return Err(ApiError::Conflict);
        }
        load(store, id).await
    }

    /// Writes another acta number over a called or held meeting's, recorded with the one it had.
    pub async fn renumber(&self, id: MeetingId, n: u32) -> Result<Meeting, ApiError> {
        let store = &self.app.store;
        let meeting = load(store, id).await?;
        let current = meeting.number.ok_or(AgendaError::NotCalled)?;
        if !store.renumber(meeting.id, written(current, Some(n))?, self.acting_by(|may| may.run_board)).await? {
            return Err(ApiError::Agenda(AgendaError::NotCalled));
        }
        load(store, id).await
    }

    /// Time and place, in any state.
    pub async fn set_details(&self, id: MeetingId, details: &MeetingDetails) -> Result<Meeting, ApiError> {
        details.check(&self.setup)?;
        let store = &self.app.store;
        let meeting = load(store, id).await?;
        store.set_details(meeting.id, details).await?;
        load(store, id).await
    }

    /// Only into a known section of a draft. The slip's activity, when
    /// new, is recorded in the same write for the slip's office, with
    /// whoever typed the slip as its author. The point's source is the
    /// paper slip's pages and its typist, or the app and whoever entered it.
    pub async fn add_item(&self, id: MeetingId, point: &NewPoint) -> Result<Meeting, ApiError> {
        let NewPoint { item, new_activity, paper } = point;
        let store = &self.app.store;
        let meeting = load(store, id).await?;
        meeting.check_new_item(item, &self.setup)?;
        if item.activity.is_some() && new_activity.is_some() {
            return Err(ApiError::Agenda(AgendaError::TwoActivities));
        }
        let pages = paper.iter().flatten();
        if let Some(scan) = store.missing_scan(&item.scans.iter().chain(pages).copied().collect::<Vec<_>>()).await? {
            return Err(ApiError::Agenda(AgendaError::UnknownScan(scan)));
        }
        let (activities, latest) = self.activities().await?;
        if let Some(activity) = item.activity.filter(|a| activities.activity(*a).is_none()) {
            return Err(ApiError::Activity(ActivityError::UnknownActivity(activity)));
        }
        if let Some(plan) = item.plan.filter(|p| activities.plan(*p).is_none()) {
            return Err(ApiError::Activity(ActivityError::UnknownPlan(plan)));
        }
        let typist = self.acting_by(|may| may.run_board);
        let source = match paper {
            Some(scans) => Source::Paper { typist, scans: scans.clone() },
            None => Source::InApp { by: typist },
        };
        let mut item = item.clone();
        let event = new_activity.clone().map(ActivityEvent::AddActivity);
        if let Some(event) = &event {
            if !Activities::may_transcribe(&self.setup, self.today, &typist) {
                return Err(ApiError::Forbidden("typing a slip's activity needs the charge that carries the agenda"));
            }
            activities.clone().apply(&self.setup, &Recorded { at: String::new(), by: typist, event: event.clone() })?;
            item.activity = Some(activities.next_activity());
        }
        match store.add_item(meeting.id, &item, &source, event.as_ref().map(|e| (latest, typist, e))).await? {
            Ok(_) => load(store, id).await,
            Err(Refused::AgendaClosed) => Err(ApiError::Agenda(AgendaError::AgendaClosed)),
            Err(Refused::Stale) => Err(ApiError::Stale),
        }
    }

    /// Only from a draft.
    pub async fn remove_item(&self, id: MeetingId, item: ItemId) -> Result<Meeting, ApiError> {
        let store = &self.app.store;
        let meeting = load(store, id).await?;
        if !meeting.items.iter().any(|i| i.id == item) {
            return Err(ApiError::NotFound);
        }
        if !store.remove_item(meeting.id, item).await? {
            return Err(ApiError::Agenda(AgendaError::AgendaClosed));
        }
        load(store, id).await
    }
}

pub(super) async fn load(store: &Store, id: MeetingId) -> Result<Meeting, ApiError> {
    store.meeting(id).await?.ok_or(ApiError::NotFound)
}

/// The board's next acta number in the meeting's calendar year, after the
/// app's own numbers and the paper book's last one.
pub(super) async fn next_number(store: &Store, meeting: &Meeting) -> Result<ActaNumber, ApiError> {
    let year = meeting.date.year;
    let last_on_paper = store.last_on_paper(VotingBody::Board, year).await?;
    Ok(ActaNumber::next(VotingBody::Board, year, &store.acta_numbers().await?, last_on_paper))
}

/// `offered`, or the same body and year with `n` written instead.
fn written(offered: ActaNumber, n: Option<u32>) -> Result<ActaNumber, AgendaError> {
    match n {
        Some(0) => Err(AgendaError::NumberZero),
        Some(n) => Ok(ActaNumber { n, ..offered }),
        None => Ok(offered),
    }
}
