//! The board's actas: the board reads them (`ReadBoard`), the clerk and the
//! first elder record and correct them (`RecordActas`), and a desk sees
//! only the outcomes of its own points (`ReadSetup`).

use domain::{
    ChargeId, Source,
    acta::{ActaRecord, DeskOutcome, NewActa, RecordedActa, outcomes_for_office},
    activity::{Recorded, approvals, approvals_after_correction},
    agenda::{AgendaError, MeetingId},
    setup::VotingBody,
};

use super::board::{load, next_number};
use super::{ApiError, Can, ReadBoard, ReadSetup, RecordActas};
use crate::store::{ActaWrite, Refused};

impl Can<ReadBoard> {
    /// Every version, oldest first, with the current one's flags.
    pub async fn acta(&self, id: MeetingId) -> Result<ActaRecord, ApiError> {
        let meeting = load(&self.app.store, id).await?;
        let versions = self.app.store.acta_versions(meeting.id).await?;
        let flags = versions.last().map(|v| v.acta.flags(&meeting.items, self.setup.board_quorum())).unwrap_or_default();
        Ok(ActaRecord { versions, flags })
    }
}

impl Can<RecordActas> {
    /// Records the meeting's acta, or corrects version `after`, and marks
    /// the meeting held. The acta takes the meeting's number (the next one
    /// when it was never called) and names whoever records it as its
    /// typist or author. Its approvals go to the activities' history in
    /// the same write. 409 when another version or activity event came first.
    pub async fn record_acta(&self, id: MeetingId, new: NewActa) -> Result<RecordedActa, ApiError> {
        let NewActa { after, mut acta } = new;
        let store = &self.app.store;
        let meeting = load(store, id).await?;
        let by = self.acting_by(|may| may.record_actas);
        acta.meeting = meeting.id;
        acta.number = match meeting.number {
            Some(number) => number,
            None => next_number(store, &meeting).await?,
        };
        acta.source = match acta.source {
            Source::Paper { typist: _, scans } => Source::Paper { typist: by, scans },
            Source::InApp { by: _ } => Source::InApp { by },
        };
        acta.check(&meeting, &self.setup)?;
        if let Source::Paper { scans, .. } = &acta.source
            && let Some(scan) = store.missing_scan(scans).await?
        {
            return Err(ApiError::Agenda(AgendaError::UnknownScan(scan)));
        }
        let versions = store.acta_versions(meeting.id).await?;
        if versions.len() as u32 != after {
            return Err(ApiError::Stale);
        }
        let (activities, latest) = self.activities().await?;
        let events = match versions.last() {
            None => approvals(&acta, &meeting.items),
            Some(previous) => approvals_after_correction(&previous.acta, &acta, &meeting.items, &activities),
        };
        let mut checked = activities;
        for event in &events {
            checked.apply(&self.setup, &Recorded { at: String::new(), by, event: event.clone() })?;
        }
        let write = ActaWrite { after, acta: &acta, by, activities_after: latest, events: &events };
        store.record_acta(write).await?.map_err(|_: Refused| ApiError::Stale)
    }

    /// The last acta the paper book reached in `year`, so the app's first
    /// acta that year follows it. Written again, the latest counts.
    pub async fn set_last_on_paper(&self, body: VotingBody, year: u16, last: u32) -> Result<(), ApiError> {
        Ok(self.app.store.set_last_on_paper(body, year, last, self.acting_by(|may| may.record_actas)).await?)
    }
}

impl Can<ReadSetup> {
    /// What the board decided about the points of desk `charge`'s office.
    /// Only for whoever holds that desk, and the developer.
    pub async fn desk_outcomes(&self, charge: ChargeId) -> Result<Vec<DeskOutcome>, ApiError> {
        let own = self.viewer.desks.iter().find(|d| d.charge.id == charge).map(|d| &d.charge);
        let office = match own {
            Some(desk) => desk.office.clone(),
            None if self.developer => self.setup.charges().iter().find(|c| c.id == charge).ok_or(ApiError::NotFound)?.office.clone(),
            None => return Err(ApiError::Forbidden("a desk's outcomes are for whoever holds it")),
        };
        let store = &self.app.store;
        Ok(outcomes_for_office(&office, &store.actas().await?, &store.meetings().await?))
    }
}
