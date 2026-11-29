//! Meetings, agenda items, actas, the activities' history, scans, the
//! church setup's history and the sessions of those signed in, in SQLite. Enums are stored as their serde names so the
//! database reads the same as the API.

use std::{fmt, str::FromStr};

use domain::access::Person;
use domain::acta::{Acta, ActaHistory, ActaNumber, NumberChange, RecordedActa};
use domain::activity::{ActivityEvent, ActivityId, PlanId, Recorded};
use domain::agenda::{AgendaItem, ItemId, Meeting, MeetingDetails, MeetingId, MeetingState, NewItem, NewMeeting, Request};
use domain::catalog::{AgendaSection, OfficeId};
use domain::setup::{Approval, Change, Entry, EntryId, NewEntry, Setup, SetupError, Vote, VotingBody};
use domain::{Actor, Date, ScanId, Source};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use sqlx::{
    Row, SqliteConnection, SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteRow},
};

#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
}

pub type Result<T> = std::result::Result<T, sqlx::Error>;

/// Why `seed` or `record` wrote nothing.
#[derive(Debug)]
pub enum RecordError {
    /// The domain refused the entry.
    Rejected(SetupError),
    Storage(sqlx::Error),
}

impl From<SetupError> for RecordError {
    fn from(e: SetupError) -> Self {
        Self::Rejected(e)
    }
}

impl From<sqlx::Error> for RecordError {
    fn from(e: sqlx::Error) -> Self {
        Self::Storage(e)
    }
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected(e) => e.fmt(f),
            Self::Storage(e) => e.fmt(f),
        }
    }
}

/// A browser's sign-in as WorkOS vouched for it: who signed in, and
/// nothing about what they may do.
#[derive(Debug)]
pub struct Session {
    pub workos_user: String,
    /// Verified by WorkOS.
    pub email: String,
    pub name: String,
    /// The `sid` of WorkOS's access token, so logout can end the WorkOS session too.
    pub workos_session: String,
}

/// Sessions are kept by the SHA-256 of their token, so a copy of the
/// database signs nobody in.
fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

fn name<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        other => unreachable!("stored enums serialize as strings, got {other:?}"),
    }
}

fn parse<T: DeserializeOwned>(text: String) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(text)).map_err(|e| sqlx::Error::Decode(e.into()))
}

fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("stored values serialize")
}

fn from_json<T: DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|e| sqlx::Error::Decode(e.into()))
}

fn number_from(row: &SqliteRow) -> Result<Option<ActaNumber>> {
    let (Some(body), Some(year), Some(n)) =
        (row.try_get::<Option<String>, _>("acta_body")?, row.try_get::<Option<i64>, _>("acta_year")?, row.try_get::<Option<i64>, _>("acta_n")?)
    else {
        return Ok(None);
    };
    Ok(Some(ActaNumber { body: parse(body)?, year: year as u16, n: n as u32 }))
}

/// Why a write that checks what it read first wrote nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The meeting is no longer a draft.
    AgendaClosed,
    /// Another request wrote first: a newer acta version or activity event.
    Stale,
}

/// A scan as stored.
pub struct StoredScan {
    pub media_type: String,
    pub bytes: Vec<u8>,
    pub by: Actor,
}

/// A scan ready to keep, already downscaled.
pub struct NewScan {
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
    pub size: Option<(u32, u32)>,
}

/// One acta version to record, with the approvals it writes to the
/// activities' history. All or nothing.
pub struct ActaWrite<'a> {
    /// The version the clerk corrected, 0 for a first acta.
    pub after: u32,
    pub acta: &'a Acta,
    pub by: Actor,
    /// The activities' last event id that `events` were worked out from.
    pub activities_after: u32,
    pub events: &'a [ActivityEvent],
}

/// Appends `events` after event `after`. The caller has checked that
/// `after` is still the last one.
async fn insert_events(conn: &mut SqliteConnection, after: u32, by: Actor, events: &[ActivityEvent]) -> Result<()> {
    for (n, event) in events.iter().enumerate() {
        sqlx::query("INSERT INTO activity_events (id, by_actor, event) VALUES (?, ?, ?)")
            .bind(i64::from(after) + n as i64 + 1)
            .bind(json(&by))
            .bind(json(event))
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

async fn latest_event(conn: &mut SqliteConnection) -> Result<u32> {
    let latest: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(id), 0) FROM activity_events").fetch_one(conn).await?;
    Ok(latest as u32)
}

/// What a point's slip asks beyond its section, title and presenter, as
/// the `slip` column keeps it. A slip stored when it embedded its activity
/// reads without one: activities are records of their own, named here by
/// `activity_id`, a key the old embedded `activity` never used.
#[derive(Serialize, Deserialize)]
struct Slip {
    office: Option<OfficeId>,
    request: Request,
    explanation: String,
    received_on: Option<Date>,
    scans: Vec<ScanId>,
    #[serde(default)]
    activity_id: Option<ActivityId>,
    #[serde(default)]
    plan_id: Option<PlanId>,
    #[serde(default)]
    source: Option<Source>,
}

impl Slip {
    /// A point stored before slips: only its kind, read as a request.
    fn legacy(kind: &str) -> Result<Self> {
        let request = Request::from_legacy_kind(kind).ok_or_else(|| sqlx::Error::Decode(format!("unknown legacy kind {kind}").into()))?;
        Ok(Self {
            office: None,
            request,
            explanation: String::new(),
            received_on: None,
            scans: Vec::new(),
            activity_id: None,
            plan_id: None,
            source: None,
        })
    }
}

fn item_from(row: &SqliteRow) -> Result<AgendaItem> {
    let slip = match row.try_get::<Option<String>, _>("slip")? {
        Some(json) => serde_json::from_str(&json).map_err(|e| sqlx::Error::Decode(e.into()))?,
        None => Slip::legacy(row.try_get("legacy_kind")?)?,
    };
    let Slip { office, request, explanation, received_on, scans, activity_id, plan_id, source } = slip;
    Ok(AgendaItem {
        id: ItemId(row.try_get("id")?),
        section: domain::agenda::SectionId(row.try_get("section")?),
        office,
        title: row.try_get("title")?,
        presenter: row.try_get("presenter")?,
        request,
        explanation,
        received_on,
        scans,
        activity: activity_id,
        plan: plan_id,
        source,
    })
}

fn entry_from(row: &SqliteRow) -> Result<Entry> {
    let approval = match row.try_get::<Option<String>, _>("body")? {
        None => Approval::Initial,
        Some(body) => Approval::Vote(Vote { body: parse(body)?, date: row.try_get("voted_on")?, minute: row.try_get("minute")? }),
    };
    Ok(Entry {
        id: EntryId(row.try_get("id")?),
        approval,
        change: serde_json::from_str(row.try_get("change")?).map_err(|e| sqlx::Error::Decode(e.into()))?,
        recorded_at: row.try_get("recorded_at")?,
    })
}

impl Store {
    /// Opens the database at `url`, creating it if needed, and migrates it.
    pub async fn open(url: &str) -> Result<Self> {
        let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true).foreign_keys(true);
        // An in-memory database exists per connection, so tests use one.
        let max = if url.contains(":memory:") { 1 } else { 4 };
        let pool = SqlitePoolOptions::new().max_connections(max).connect_with(options).await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }

    /// Every entry of the setup history, oldest first. Plain rows with no
    /// replay, so it answers even for a history that would not replay.
    pub async fn history(&self) -> Result<Vec<Entry>> {
        sqlx::query("SELECT id, body, voted_on, minute, change, recorded_at FROM setup_history ORDER BY id")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(entry_from)
            .collect()
    }

    /// The church's setup, replayed from its history. None until it is
    /// seeded. A history that does not replay is a decode error, like any
    /// stored value this build cannot read.
    pub async fn setup(&self) -> Result<Option<Setup>> {
        match Setup::replay(&self.history().await?) {
            Ok(setup) => Ok(Some(setup)),
            Err(SetupError::NoSetup) => Ok(None),
            Err(e) => Err(sqlx::Error::Decode(format!("the stored setup does not replay: {e}").into())),
        }
    }

    /// Records the initial setup. False when the database already has one,
    /// so seeding twice, or two servers starting at once, converge.
    pub async fn seed(&self, initial: &Change) -> std::result::Result<bool, RecordError> {
        Setup::initial(initial)?;
        Ok(self.insert(EntryId(1), &Approval::Initial, initial).await?.is_some())
    }

    /// Records a vote, the only way the history grows after the seed. It
    /// replays the history, lets the domain accept or refuse the vote, and
    /// appends it in one call, so no caller can append an unchecked change.
    pub async fn record(&self, new: &NewEntry) -> std::result::Result<Entry, RecordError> {
        let setup = self.setup().await?.ok_or(SetupError::NoSetup)?;
        setup.apply(new)?;
        self.insert(EntryId(new.after.0 + 1), &Approval::Vote(new.vote.clone()), &new.change)
            .await?
            .ok_or(RecordError::Rejected(SetupError::Stale))
    }

    /// Inserts entry `id` only while the history still ends at `id - 1`. One
    /// statement, so the check and the write cannot be separated. None when
    /// the history no longer ends there.
    async fn insert(&self, id: EntryId, approval: &Approval, change: &Change) -> Result<Option<Entry>> {
        let (body, date, minute) = match approval {
            Approval::Initial => (None, None, None),
            Approval::Vote(vote) => (Some(name(&vote.body)), Some(vote.date.as_str()), vote.minute.as_deref()),
        };
        let row = sqlx::query(
            "INSERT INTO setup_history (id, body, voted_on, minute, change)
             SELECT ?, ?, ?, ?, ? WHERE (SELECT COALESCE(MAX(id), 0) FROM setup_history) = ?
             RETURNING recorded_at",
        )
        .bind(id.0)
        .bind(body)
        .bind(date)
        .bind(minute)
        .bind(serde_json::to_string(change).expect("a change serializes"))
        .bind(id.0 - 1)
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| Ok(Entry { id, approval: approval.clone(), change: change.clone(), recorded_at: row.try_get("recorded_at")? }))
            .transpose()
    }

    pub async fn meetings(&self) -> Result<Vec<Meeting>> {
        let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM meetings ORDER BY date DESC, id DESC")
            .fetch_all(&self.pool)
            .await?;
        let mut meetings = Vec::with_capacity(ids.len());
        for id in ids {
            meetings.extend(self.meeting(MeetingId(id)).await?);
        }
        Ok(meetings)
    }

    pub async fn meeting(&self, id: MeetingId) -> Result<Option<Meeting>> {
        let Some(row) = sqlx::query(
            "SELECT id, date, kind, state, sections, time, place, acta_body, acta_year, acta_n,
                    EXISTS (SELECT 1 FROM meetings other WHERE other.id <> m.id AND other.acta_body = m.acta_body
                            AND other.acta_year = m.acta_year AND other.acta_n = m.acta_n) AS duplicate_number
             FROM meetings m WHERE id = ?",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?
        else {
            return Ok(None);
        };
        let sections: Vec<AgendaSection> = from_json(row.try_get("sections")?)?;
        let items = sqlx::query("SELECT * FROM items WHERE meeting_id = ? ORDER BY id")
            .bind(id.0)
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(item_from)
            .collect::<Result<_>>()?;
        let number_changes = sqlx::query("SELECT previous, now, by_actor, at FROM acta_number_changes WHERE meeting_id = ? ORDER BY id")
            .bind(id.0)
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(|row| {
                Ok(NumberChange {
                    previous: from_json(row.try_get("previous")?)?,
                    now: from_json(row.try_get("now")?)?,
                    by: from_json(row.try_get("by_actor")?)?,
                    at: row.try_get("at")?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Some(Meeting {
            id,
            date: parse(row.try_get("date")?)?,
            kind: parse(row.try_get("kind")?)?,
            state: parse(row.try_get("state")?)?,
            time: row.try_get::<Option<String>, _>("time")?.map(parse).transpose()?,
            place: row.try_get::<Option<String>, _>("place")?.as_deref().map(from_json).transpose()?,
            number: number_from(&row)?,
            number_changes,
            duplicate_number: row.try_get("duplicate_number")?,
            sections,
            items,
        }))
    }

    /// Every acta number given so far, for `ActaNumber::next`.
    pub async fn acta_numbers(&self) -> Result<Vec<ActaNumber>> {
        sqlx::query("SELECT acta_body, acta_year, acta_n FROM meetings WHERE acta_n IS NOT NULL")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(|row| Ok(number_from(row)?.expect("acta_n is set")))
            .collect()
    }

    /// The last acta the paper book reached in `year`, as last written; 0 when nobody wrote it.
    pub async fn last_on_paper(&self, body: VotingBody, year: u16) -> Result<u32> {
        let last: Option<i64> = sqlx::query_scalar("SELECT last FROM acta_paper_starts WHERE body = ? AND year = ? ORDER BY id DESC LIMIT 1")
            .bind(name(&body))
            .bind(year)
            .fetch_optional(&self.pool)
            .await?;
        Ok(last.unwrap_or(0) as u32)
    }

    pub async fn set_last_on_paper(&self, body: VotingBody, year: u16, last: u32, by: Actor) -> Result<()> {
        sqlx::query("INSERT INTO acta_paper_starts (body, year, last, by_actor) VALUES (?, ?, ?, ?)")
            .bind(name(&body))
            .bind(year)
            .bind(last)
            .bind(json(&by))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Calls a draft: closes its agenda and gives it `number`. When that is
    /// not the `offered` one, records who wrote it over. False when the
    /// meeting was no longer a draft.
    pub async fn call_meeting(&self, id: MeetingId, number: ActaNumber, offered: ActaNumber, by: Actor) -> Result<bool> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let done = sqlx::query("UPDATE meetings SET state = ?, acta_body = ?, acta_year = ?, acta_n = ? WHERE id = ? AND state = ?")
            .bind(name(&MeetingState::Called))
            .bind(name(&number.body))
            .bind(number.year)
            .bind(number.n)
            .bind(id.0)
            .bind(name(&MeetingState::Draft))
            .execute(&mut *tx)
            .await?;
        if done.rows_affected() != 1 {
            return Ok(false);
        }
        if number != offered {
            insert_number_change(&mut tx, id, offered, number, by).await?;
        }
        tx.commit().await?;
        Ok(true)
    }

    /// Writes `now` over the meeting's number and records it. False when
    /// the meeting has no number yet.
    pub async fn renumber(&self, id: MeetingId, now: ActaNumber, by: Actor) -> Result<bool> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let Some(row) = sqlx::query("SELECT acta_body, acta_year, acta_n FROM meetings WHERE id = ?").bind(id.0).fetch_optional(&mut *tx).await?
        else {
            return Ok(false);
        };
        let Some(previous) = number_from(&row)? else {
            return Ok(false);
        };
        if previous != now {
            sqlx::query("UPDATE meetings SET acta_body = ?, acta_year = ?, acta_n = ? WHERE id = ?")
                .bind(name(&now.body))
                .bind(now.year)
                .bind(now.n)
                .bind(id.0)
                .execute(&mut *tx)
                .await?;
            insert_number_change(&mut tx, id, previous, now, by).await?;
        }
        tx.commit().await?;
        Ok(true)
    }

    pub async fn set_details(&self, id: MeetingId, details: &MeetingDetails) -> Result<()> {
        sqlx::query("UPDATE meetings SET time = ?, place = ? WHERE id = ?")
            .bind(details.time.as_ref().map(name))
            .bind(details.place.as_ref().map(json))
            .bind(id.0)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Every version of the meeting's acta, oldest first.
    pub async fn acta_versions(&self, meeting: MeetingId) -> Result<Vec<RecordedActa>> {
        sqlx::query("SELECT version, acta, by_actor, at FROM acta_versions WHERE meeting_id = ? ORDER BY version")
            .bind(meeting.0)
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(|row| {
                Ok(RecordedActa {
                    version: row.try_get::<i64, _>("version")? as u32,
                    by: from_json(row.try_get("by_actor")?)?,
                    at: row.try_get("at")?,
                    acta: from_json(row.try_get("acta")?)?,
                })
            })
            .collect()
    }

    /// Every meeting's acta with all its versions.
    pub async fn actas(&self) -> Result<Vec<ActaHistory>> {
        let rows = sqlx::query("SELECT meeting_id, acta FROM acta_versions ORDER BY meeting_id, version").fetch_all(&self.pool).await?;
        let mut by_meeting: Vec<(i64, Vec<Acta>)> = Vec::new();
        for row in &rows {
            let meeting: i64 = row.try_get("meeting_id")?;
            let acta = from_json(row.try_get("acta")?)?;
            match by_meeting.last_mut() {
                Some((last, versions)) if *last == meeting => versions.push(acta),
                _ => by_meeting.push((meeting, vec![acta])),
            }
        }
        Ok(by_meeting.into_iter().filter_map(|(_, versions)| ActaHistory::from_versions(versions)).collect())
    }

    /// Records an acta version, marks the meeting held, and appends the
    /// approvals it writes, all at once. A meeting with no number yet takes
    /// the acta's. Refused as stale when another version or another
    /// activity event was written first.
    pub async fn record_acta(&self, write: ActaWrite<'_>) -> Result<std::result::Result<RecordedActa, Refused>> {
        let ActaWrite { after, acta, by, activities_after, events } = write;
        let meeting = acta.meeting;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let latest: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(version), 0) FROM acta_versions WHERE meeting_id = ?")
            .bind(meeting.0)
            .fetch_one(&mut *tx)
            .await?;
        if latest != i64::from(after) || (!events.is_empty() && latest_event(&mut tx).await? != activities_after) {
            return Ok(Err(Refused::Stale));
        }
        sqlx::query(
            "UPDATE meetings SET state = ?, acta_body = COALESCE(acta_body, ?), acta_year = COALESCE(acta_year, ?),
                                 acta_n = COALESCE(acta_n, ?) WHERE id = ?",
        )
        .bind(name(&MeetingState::Held))
        .bind(name(&acta.number.body))
        .bind(acta.number.year)
        .bind(acta.number.n)
        .bind(meeting.0)
        .execute(&mut *tx)
        .await?;
        let version = after + 1;
        let at: String = sqlx::query_scalar("INSERT INTO acta_versions (meeting_id, version, acta, by_actor) VALUES (?, ?, ?, ?) RETURNING at")
            .bind(meeting.0)
            .bind(version)
            .bind(json(acta))
            .bind(json(&by))
            .fetch_one(&mut *tx)
            .await?;
        insert_events(&mut tx, activities_after, by, events).await?;
        tx.commit().await?;
        Ok(Ok(RecordedActa { version, by, at, acta: acta.clone() }))
    }

    /// The activities' whole history, oldest first. Event ids run 1, 2, 3
    /// ..., so its length is the last id.
    pub async fn activity_events(&self) -> Result<Vec<Recorded>> {
        sqlx::query("SELECT by_actor, event, at FROM activity_events ORDER BY id")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(|row| Ok(Recorded { at: row.try_get("at")?, by: from_json(row.try_get("by_actor")?)?, event: from_json(row.try_get("event")?)? }))
            .collect()
    }

    /// Appends `events` only while event `after` is still the last one.
    pub async fn append_activity_events(&self, after: u32, by: Actor, events: &[ActivityEvent]) -> Result<bool> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        if latest_event(&mut tx).await? != after {
            return Ok(false);
        }
        insert_events(&mut tx, after, by, events).await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Keeps a scan, once per content: the same bytes again return the first id.
    pub async fn add_scan(&self, scan: &NewScan, by: Actor) -> Result<ScanId> {
        let hash = Sha256::digest(&scan.bytes).to_vec();
        sqlx::query("INSERT OR IGNORE INTO scans (media_type, bytes, sha256, width, height, by_actor) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(scan.media_type)
            .bind(&scan.bytes)
            .bind(&hash)
            .bind(scan.size.map(|(w, _)| w))
            .bind(scan.size.map(|(_, h)| h))
            .bind(json(&by))
            .execute(&self.pool)
            .await?;
        let id: i64 = sqlx::query_scalar("SELECT id FROM scans WHERE sha256 = ?").bind(&hash).fetch_one(&self.pool).await?;
        Ok(ScanId(id as u32))
    }

    pub async fn scan(&self, id: ScanId) -> Result<Option<StoredScan>> {
        let row = sqlx::query("SELECT media_type, bytes, by_actor FROM scans WHERE id = ?").bind(id.0).fetch_optional(&self.pool).await?;
        row.map(|row| Ok(StoredScan { media_type: row.try_get("media_type")?, bytes: row.try_get("bytes")?, by: from_json(row.try_get("by_actor")?)? }))
            .transpose()
    }

    /// The first of `ids` that names no scan.
    pub async fn missing_scan(&self, ids: &[ScanId]) -> Result<Option<ScanId>> {
        for id in ids {
            let found: Option<i64> = sqlx::query_scalar("SELECT id FROM scans WHERE id = ?").bind(id.0).fetch_optional(&self.pool).await?;
            if found.is_none() {
                return Ok(Some(*id));
            }
        }
        Ok(None)
    }

    pub async fn create_meeting(&self, new: &NewMeeting, sections: &[AgendaSection]) -> Result<MeetingId> {
        let sections = serde_json::to_string(sections).expect("sections serialize");
        let id = sqlx::query("INSERT INTO meetings (date, kind, state, sections) VALUES (?, ?, ?, ?)")
            .bind(&new.date)
            .bind(name(&new.kind))
            .bind(name(&MeetingState::Draft))
            .bind(sections)
            .execute(&self.pool)
            .await?
            .last_insert_rowid();
        Ok(MeetingId(id))
    }

    /// Moves the meeting from `from` to `to`. False when another request
    /// changed its state first.
    pub async fn set_state(&self, id: MeetingId, from: MeetingState, to: MeetingState) -> Result<bool> {
        let done = sqlx::query("UPDATE meetings SET state = ? WHERE id = ? AND state = ?")
            .bind(name(&to))
            .bind(id.0)
            .bind(name(&from))
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() == 1)
    }

    /// Adds an item only while the meeting is still a draft, with
    /// `activity`, the event that records the activity on its slip's back,
    /// appended after event `after` in the same write.
    pub async fn add_item(
        &self,
        meeting: MeetingId,
        item: &NewItem,
        source: &Source,
        activity: Option<(u32, Actor, &ActivityEvent)>,
    ) -> Result<std::result::Result<ItemId, Refused>> {
        let slip = Slip {
            office: item.office.clone(),
            request: item.request,
            explanation: item.explanation.trim().to_owned(),
            received_on: item.received_on,
            scans: item.scans.clone(),
            activity_id: item.activity,
            plan_id: item.plan,
            source: Some(source.clone()),
        };
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        if let Some((after, by, event)) = activity {
            if latest_event(&mut tx).await? != after {
                return Ok(Err(Refused::Stale));
            }
            insert_events(&mut tx, after, by, std::slice::from_ref(event)).await?;
        }
        let done = sqlx::query(
            "INSERT INTO items (meeting_id, section, title, presenter, slip)
             SELECT ?, ?, ?, ?, ? WHERE EXISTS (SELECT 1 FROM meetings WHERE id = ? AND state = ?)",
        )
        .bind(meeting.0)
        .bind(&item.section.0)
        .bind(item.title.trim())
        .bind(item.presenter.as_deref().map(str::trim).filter(|p| !p.is_empty()))
        .bind(json(&slip))
        .bind(meeting.0)
        .bind(name(&MeetingState::Draft))
        .execute(&mut *tx)
        .await?;
        if done.rows_affected() != 1 {
            return Ok(Err(Refused::AgendaClosed));
        }
        let id = ItemId(done.last_insert_rowid());
        tx.commit().await?;
        Ok(Ok(id))
    }

    /// Removes an item while the meeting is still a draft.
    pub async fn remove_item(&self, meeting: MeetingId, item: ItemId) -> Result<bool> {
        let done = sqlx::query(
            "DELETE FROM items WHERE id = ? AND meeting_id = ?
             AND EXISTS (SELECT 1 FROM meetings WHERE id = ? AND state = ?)",
        )
        .bind(item.0)
        .bind(meeting.0)
        .bind(meeting.0)
        .bind(name(&MeetingState::Draft))
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    /// Keeps `session` under `token` until `expires_at`, and deletes every
    /// session expired at `now`, so the table holds only live ones without
    /// a background task.
    pub async fn open_session(&self, token: &str, session: &Session, now: i64, expires_at: i64) -> Result<()> {
        sqlx::query("DELETE FROM sessions WHERE expires_at <= ?").bind(now).execute(&self.pool).await?;
        sqlx::query(
            "INSERT INTO sessions (token_hash, workos_user, email, name, workos_session, expires_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(token_hash(token))
        .bind(&session.workos_user)
        .bind(&session.email)
        .bind(&session.name)
        .bind(&session.workos_session)
        .bind(expires_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Who is signed in under `token`, if that session is live at `now`.
    pub async fn signed_in(&self, token: &str, now: i64) -> Result<Option<Person>> {
        let row = sqlx::query("SELECT email, name FROM sessions WHERE token_hash = ? AND expires_at > ?")
            .bind(token_hash(token))
            .bind(now)
            .fetch_optional(&self.pool)
            .await?;
        row.map(|row| Ok(Person { email: row.try_get("email")?, name: row.try_get("name")? })).transpose()
    }

    /// Ends the session `token` names and returns its WorkOS session id.
    /// None when it had already ended, so signing out twice is harmless.
    pub async fn close_session(&self, token: &str) -> Result<Option<String>> {
        sqlx::query_scalar("DELETE FROM sessions WHERE token_hash = ? RETURNING workos_session")
            .bind(token_hash(token))
            .fetch_optional(&self.pool)
            .await
    }
}

async fn insert_number_change(conn: &mut SqliteConnection, id: MeetingId, previous: ActaNumber, now: ActaNumber, by: Actor) -> Result<()> {
    sqlx::query("INSERT INTO acta_number_changes (meeting_id, previous, now, by_actor) VALUES (?, ?, ?, ?)")
        .bind(id.0)
        .bind(json(&previous))
        .bind(json(&now))
        .bind(json(&by))
        .execute(conn)
        .await?;
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A database file of its own for one test, removed when dropped.
    pub struct TempDatabase(std::path::PathBuf);

    impl TempDatabase {
        pub fn new(test: &str) -> Self {
            Self(std::env::temp_dir().join(format!("mayordomo-{test}-{}.db", std::process::id())))
        }

        pub fn url(&self) -> String {
            format!("sqlite://{}", self.0.display())
        }
    }

    impl Drop for TempDatabase {
        fn drop(&mut self) {
            for suffix in ["", "-journal", "-wal", "-shm"] {
                let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display()));
            }
        }
    }

    fn church(name: &str) -> Change {
        Change { church: Some(name.into()), ..Change::default() }
    }

    fn session(email: &str) -> Session {
        Session {
            workos_user: format!("user_for_{email}"),
            email: email.into(),
            name: "Ana Rojas".into(),
            workos_session: format!("session_for_{email}"),
        }
    }

    async fn emails_signed_in(store: &Store, tokens: &[&str], now: i64) -> Vec<Option<String>> {
        let mut emails = Vec::new();
        for token in tokens {
            emails.push(store.signed_in(token, now).await.unwrap().map(|person| person.email));
        }
        emails
    }

    #[tokio::test]
    async fn a_session_is_kept_by_the_hash_of_its_token_until_it_expires() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        store.open_session("token-a", &session("ana@example.org"), 100, 200).await.unwrap();
        assert_eq!(emails_signed_in(&store, &["token-a", "token-b"], 199).await, [Some("ana@example.org".into()), None]);
        assert_eq!(emails_signed_in(&store, &["token-a"], 200).await, [None], "it ends at expires_at");
        let kept: Vec<u8> = sqlx::query_scalar("SELECT token_hash FROM sessions").fetch_one(&store.pool).await.unwrap();
        assert_eq!(kept, Sha256::digest(b"token-a").to_vec());
    }

    #[tokio::test]
    async fn closing_a_session_twice_returns_its_workos_session_once() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        store.open_session("token-a", &session("ana@example.org"), 100, 200).await.unwrap();
        assert_eq!(store.close_session("token-a").await.unwrap().as_deref(), Some("session_for_ana@example.org"));
        assert_eq!(store.close_session("token-a").await.unwrap(), None);
        assert_eq!(emails_signed_in(&store, &["token-a"], 150).await, [None]);
    }

    #[tokio::test]
    async fn opening_a_session_deletes_the_expired_ones() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        store.open_session("expired", &session("ana@example.org"), 100, 200).await.unwrap();
        store.open_session("live", &session("luis@example.org"), 100, 900).await.unwrap();
        store.open_session("new", &session("ana@example.org"), 300, 1_000).await.unwrap();
        let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions").fetch_one(&store.pool).await.unwrap();
        assert_eq!(rows, 2);
    }

    #[tokio::test]
    async fn two_votes_on_the_same_entry_record_exactly_one() {
        let database = TempDatabase::new("vote-race");
        let store = Store::open(&database.url()).await.unwrap();
        store.seed(&church("Iglesia")).await.unwrap();
        let rename = |name: &str| NewEntry {
            after: EntryId(1),
            vote: Vote { body: domain::setup::VotingBody::Church, date: "2026-04-11".into(), minute: None },
            change: church(name),
        };
        let (central, north) = (rename("Iglesia Central"), rename("Iglesia Norte"));
        // Two open connections let both votes read entry 1 before either
        // writes. With one, the second vote would only see the first one's row.
        let (warm, _) = tokio::join!(store.history(), store.history());
        warm.unwrap();
        let (a, b) = tokio::join!(store.record(&central), store.record(&north));
        assert_eq!([a.is_ok(), b.is_ok()].iter().filter(|ok| **ok).count(), 1, "{a:?} {b:?}");
        assert!(matches!(a.err().or(b.err()), Some(RecordError::Rejected(SetupError::Stale))));
        assert_eq!(store.history().await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn acta_versions_and_the_activities_history_cannot_be_rewritten() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO meetings (date, kind, state, sections) VALUES ('2026-12-06', 'regular', 'held', '[]');
             INSERT INTO acta_versions (meeting_id, version, acta, by_actor) VALUES (1, 1, '{}', '\"developer\"');
             INSERT INTO activity_events (id, by_actor, event) VALUES (1, '\"developer\"', '{}');",
        )
        .execute(&store.pool)
        .await
        .unwrap();
        for (sql, reason) in [
            ("UPDATE acta_versions SET acta = '[]'", "acta versions are append-only"),
            ("DELETE FROM acta_versions", "acta versions are append-only"),
            ("UPDATE activity_events SET event = '[]'", "the activities history is append-only"),
            ("DELETE FROM activity_events", "the activities history is append-only"),
        ] {
            let err = sqlx::query(sql).execute(&store.pool).await.expect_err(sql).to_string();
            assert!(err.contains(reason), "{sql}: {err}");
        }
    }

    #[tokio::test]
    async fn the_setup_history_cannot_be_rewritten() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let refused = |sql: &'static str| {
            let pool = store.pool.clone();
            async move { sqlx::query(sql).execute(&pool).await.expect_err(sql).to_string() }
        };
        let err = refused("INSERT INTO setup_history (id, minute, change) VALUES (1, 'Acta 1', '{}')").await;
        assert!(err.contains("CHECK"), "an initial setup has no minute: {err}");

        assert!(store.seed(&church("Iglesia")).await.unwrap());
        assert!(!store.seed(&church("Otra")).await.unwrap(), "a second seed writes nothing");
        let err = refused("INSERT INTO setup_history (id, change) VALUES (2, '{}')").await;
        assert!(err.contains("CHECK"), "every later entry has a vote: {err}");
        for sql in ["UPDATE setup_history SET change = '{}'", "DELETE FROM setup_history"] {
            let err = refused(sql).await;
            assert!(err.contains("the setup history is append-only"), "{sql}: {err}");
        }

        let history = store.history().await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].change.church.as_deref(), Some("Iglesia"));
    }

    /// A database migrated only through `migrations`, as an older build left it.
    async fn migrated_through(database: &TempDatabase, name: &str, migrations: &[&str]) -> SqlitePool {
        let before = std::env::temp_dir().join(format!("mayordomo-migrations-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&before).unwrap();
        for file in migrations {
            std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations").join(file), before.join(file)).unwrap();
        }
        let options = SqliteConnectOptions::from_str(&database.url()).unwrap().create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await.unwrap();
        sqlx::migrate::Migrator::new(before.as_path()).await.unwrap().run(&pool).await.unwrap();
        std::fs::remove_dir_all(&before).unwrap();
        pool
    }

    #[tokio::test]
    async fn meetings_called_before_acta_numbers_take_them_in_date_order_each_year() {
        let database = TempDatabase::new("numbers-backfill");
        let migrations = ["0001_meetings.sql", "0002_setup_history.sql", "0003_sessions.sql", "0004_point_slips.sql"];
        let pool = migrated_through(&database, "before-numbers", &migrations).await;
        sqlx::raw_sql(
            "INSERT INTO meetings (date, kind, state, sections) VALUES
                 ('2026-12-06', 'regular', 'held', '[]'), ('2026-11-01', 'regular', 'held', '[]'),
                 ('2027-01-10', 'regular', 'called', '[]'), ('2026-12-20', 'regular', 'draft', '[]');
             INSERT INTO items (meeting_id, section, title, presenter, slip) VALUES
                 (1, 'finanzas', 'Informe', NULL,
                  '{\"office\":\"tesorero\",\"request\":\"accept_report\",\"explanation\":\"\",\"received_on\":null,\"scans\":[]}');",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;

        let store = Store::open(&database.url()).await.unwrap();
        let mut numbers = Vec::new();
        for id in 1..=4 {
            numbers.push(store.meeting(MeetingId(id)).await.unwrap().unwrap().number.map(|n| (n.year, n.n)));
        }
        assert_eq!(numbers, [Some((2026, 2)), Some((2026, 1)), Some((2027, 1)), None]);
        let point = &store.meeting(MeetingId(1)).await.unwrap().unwrap().items[0];
        assert_eq!((point.request, point.activity, &point.source), (Request::AcceptReport, None, &None));
    }

    #[tokio::test]
    async fn points_stored_before_slips_read_their_kind_as_a_request() {
        let database = TempDatabase::new("legacy-points");
        let pool = migrated_through(&database, "before-slips", &["0001_meetings.sql", "0002_setup_history.sql", "0003_sessions.sql"]).await;
        sqlx::raw_sql(
            "INSERT INTO meetings (date, kind, state, sections) VALUES ('2026-12-06', 'regular', 'draft', '[]');
             INSERT INTO items (meeting_id, section, title, kind, status, presenter) VALUES
                 (1, 'finanzas', 'Informe', 'informative', 'discussed', NULL),
                 (1, 'planes-de-departamentos', 'Campamento', 'vote', 'approved', 'Daniel'),
                 (1, 'finanzas', 'Sillas', 'budget', 'proposed', NULL);",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;

        let store = Store::open(&database.url()).await.unwrap();
        let meeting = store.meeting(MeetingId(1)).await.unwrap().unwrap();
        let read: Vec<(&str, Request, Option<&str>)> =
            meeting.items.iter().map(|i| (i.title.as_str(), i.request, i.presenter.as_deref())).collect();
        assert_eq!(
            read,
            [
                ("Informe", Request::Inform, None),
                ("Campamento", Request::OtherDecision, Some("Daniel")),
                ("Sillas", Request::ApproveExpense { amount: None }, None),
            ]
        );
        assert!(meeting.items.iter().all(|i| i.office.is_none() && i.source.is_none()));
    }

    #[tokio::test]
    async fn a_slip_stored_with_its_activity_embedded_still_reads() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let slip = r#"{"office":"ministerio-joven","request":"approve_plan","explanation":"","received_on":null,"scans":[],
                       "activity":{"name":"Campamento","purpose":"","audience":"","people_needed":"","other_office":null,
                                   "dates":{"day":"2026-12-26"},"time":null,"place":null,"origin":"local","budget":null}}"#;
        sqlx::query("INSERT INTO meetings (date, kind, state, sections) VALUES ('2026-12-06', 'regular', 'draft', '[]')")
            .execute(&store.pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO items (meeting_id, section, title, slip) VALUES (1, 'planes-de-departamentos', 'Campamento', ?)")
            .bind(slip)
            .execute(&store.pool)
            .await
            .unwrap();
        let meeting = store.meeting(MeetingId(1)).await.unwrap().unwrap();
        let read: Vec<(&str, Request, bool)> = meeting.items.iter().map(|i| (i.title.as_str(), i.request, i.activity.is_none())).collect();
        assert_eq!(read, [("Campamento", Request::ApprovePlan, true)]);
    }
}
