//! Activities and plans, behind `ReadSetup`. Which events a viewer may
//! record is the domain's `Activities::may_record`, asked here per charge.

use domain::activity::{ActivitiesView, NewActivityEvent, Recorded};
use domain::roster::holds;

use super::{ApiError, Can, ReadSetup};

impl Can<ReadSetup> {
    /// Everything for a board member or whoever runs the board; otherwise
    /// only the offices the viewer's desks serve.
    pub async fn activities_view(&self) -> Result<ActivitiesView, ApiError> {
        let (activities, latest) = self.activities().await?;
        let everything = self.viewer.may.read_board;
        Ok(activities.view(latest, |office| everything || self.viewer.desks.iter().any(|d| holds(&self.setup, &d.charge, office))))
    }

    /// Records `new.event` as the first of the viewer's charges allowed to,
    /// while `new.after` is still the last event. 409 when another came first.
    pub async fn record_activity(&self, new: NewActivityEvent) -> Result<ActivitiesView, ApiError> {
        let NewActivityEvent { after, event } = new;
        let (mut activities, latest) = self.activities().await?;
        if latest != after {
            return Err(ApiError::Stale);
        }
        let by = self
            .actor(|actor| activities.may_record(&self.setup, self.today, actor, &event))
            .ok_or(ApiError::Forbidden("only the office's own charges change its activities and plans"))?;
        activities.apply(&self.setup, &Recorded { at: String::new(), by, event: event.clone() })?;
        if !self.app.store.append_activity_events(after, by, &[event]).await? {
            return Err(ApiError::Stale);
        }
        self.activities_view().await
    }
}
