//! Running a session: images come in from the source, workers recognise (and grade) them, results
//! go to the database and to the UI as events, and — when asked — to Cards Cloud.
//!
//! One task per running session, controlled by a pause flag and a cancellation token:
//! * the **ingest** task turns source units into queued items (thumbnail + preview made first);
//! * the **dispatcher** claims queued items in order, up to `concurrency` at a time, while not paused;
//! * the **grading poller** waits for Ximilar's async grading and crop jobs (they survive pause, stop and
//!   restarts);
//! * the **sync** task mirrors finished items to Cards Cloud (see [`crate::sync`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, watch, Notify, Semaphore};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::crop::{self, Quad};
use crate::db::{Db, JobKind};
use crate::ebay::listing::{Kind, MAX_TITLE};
use crate::ebay::sync::{EbayProgress, Job};
use crate::ebay::title;
use crate::ebay::EbayAuth;
use crate::error::{Error, Result};
use crate::imaging;
use crate::llm::{self, LlmClient};
use crate::local::grade::CardGrading;
use crate::local::{Device, LocalModels};
use crate::model::*;
use crate::pairing::Unit;
use crate::settings::{Secret, SettingsStore};
use crate::source;
use crate::source::csv_file::CsvRow;
use crate::ximilar::cards_cloud::CardsCloudApi;
use crate::ximilar::grading::{self, JobStatus};
use crate::ximilar::http::{ApiError, Failure, XimilarClient};
use crate::ximilar::recognition::{self, RecognitionOptions, SPORTS, TCG_GAMES};

pub const EVENT_SESSION: &str = "session-updated";
pub const EVENT_ITEM: &str = "item-updated";
pub const EVENT_EBAY: &str = "ebay-progress";
/// A session was deleted (the payload is its id): pages showing it drop it.
pub const EVENT_SESSION_DELETED: &str = "session-deleted";
const GRADING_POLL: Duration = Duration::from_secs(3);

/// Where progress goes: the webview in the app, a recorder in tests.
pub trait EventSink: Send + Sync {
    fn session(&self, session: Session);
    fn item(&self, item: ItemSummary);
    fn ebay(&self, _progress: &EbayProgress) {}
    fn session_deleted(&self, _id: &str) {}
    /// A run ended on its own (not stopped): tell the user if they are looking elsewhere, in the app's language.
    fn finished(&self, _session: &Session, _language: &str) {}
}

impl EventSink for AppHandle {
    fn session(&self, session: Session) {
        let _ = self.emit(EVENT_SESSION, session);
    }

    fn item(&self, item: ItemSummary) {
        let _ = self.emit(EVENT_ITEM, item);
    }

    fn ebay(&self, progress: &EbayProgress) {
        let _ = self.emit(EVENT_EBAY, progress);
    }

    fn session_deleted(&self, id: &str) {
        let _ = self.emit(EVENT_SESSION_DELETED, id);
    }

    fn finished(&self, session: &Session, language: &str) {
        use tauri::Manager;
        use tauri_plugin_notification::NotificationExt;
        let focused = self
            .get_webview_window("main")
            .and_then(|w| w.is_focused().ok())
            .unwrap_or(false);
        if !focused {
            let _ = self
                .notification()
                .builder()
                .title(&session.name)
                .body(crate::i18n::finished_text(session, language))
                .show();
        }
    }
}

struct EbayJob {
    cancel: CancellationToken,
    progress: EbayProgress,
}

struct RunControl {
    paused: watch::Sender<bool>,
    cancel: CancellationToken,
}

pub struct Runner {
    /// Only needed to start the Windows scanner sidecar.
    app: Option<AppHandle>,
    events: Arc<dyn EventSink>,
    pub db: Db,
    pub settings: Arc<SettingsStore>,
    pub data_dir: PathBuf,
    runs: Mutex<HashMap<String, RunControl>>,
    syncs: Mutex<HashMap<String, CancellationToken>>,
    ebay_jobs: Mutex<HashMap<String, EbayJob>>,
    /// Running marketplace exports (Whatnot uploads pictures), by session.
    pub exports: Mutex<HashMap<String, CancellationToken>>,
    /// The eBay access token.
    pub ebay: EbayAuth,
    /// On-device models (downloads, the loaded model).
    pub local: Arc<LocalModels>,
    /// Cards waiting for an AI agent to identify, price, grade or crop them, by item id (a card waits for one
    /// thing at a time).
    agent_waits: Mutex<HashMap<i64, AgentWait>>,
}

/// What a card waits for an AI agent to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentTask {
    /// Identify it (`next_cards_to_identify` / `identify_cards`).
    Identify,
    /// Price it, once identified (`next_cards_to_price` / `price_cards`).
    Price,
    /// Rate its sides, for its grade or condition (`next_cards_to_grade` / `grade_cards`).
    Grade,
    /// Find its corners, for the crop (`next_cards_to_crop` / `crop_cards`).
    Crop,
}

impl AgentTask {
    /// What the card waits to be.
    fn done(self) -> &'static str {
        match self {
            AgentTask::Identify => "identified",
            AgentTask::Price => "priced",
            AgentTask::Grade => "graded",
            AgentTask::Crop => "cropped",
        }
    }
}

/// One side of a card to cut ("front", "back"): its corners on the picture of it that was shown, or why it has
/// none.
pub type SideCorners = (&'static str, std::result::Result<Quad, String>);

/// What an AI agent says about a card it was shown (MCP `identify_cards`, `price_cards`, `grade_cards`,
/// `crop_cards`).
#[derive(Debug, Clone)]
pub enum AgentAnswer {
    Identified {
        id_type: String,
        card: Box<CardFields>,
        /// The agent's own certainty: high, medium or low.
        certainty: Option<String>,
        note: String,
        /// The listing title it wrote; empty = the automatic one.
        title: String,
        /// The label of the slab the card is in.
        slab: Option<SlabLabel>,
    },
    /// It couldn't tell: the card fails with the note, and Retry offers it again.
    Unidentified { note: String },
    /// The card's price in `currency` (ISO 4217; US dollars unless the agent says), and why.
    Priced {
        price: f64,
        currency: String,
        note: String,
    },
    /// Which of the card's eBay listings (its last search's) are the card: their median is its price. None of
    /// them is a card without a price, not a failure.
    Kept { ids: Vec<String>, note: String },
    /// It found no price: only the card's price fails, with the note.
    Unpriced { note: String },
    /// The card's grade or condition, worked out from what it said of each side (`local::grade::judge`), with what
    /// it was asked: the session's options may have changed since the card began to wait.
    Graded {
        grading: CardGrading,
        mode: GradingMode,
        /// The condition scale (`local::grade::SCALES`).
        scale: &'static str,
        note: String,
    },
    /// The picture shows no card to grade: only the grading fails, with the note.
    NoCard { note: String },
    /// Where the card's sides are in their pictures: Cardloader cuts them out.
    Cropped {
        sides: Vec<SideCorners>,
        note: String,
    },
    /// It found no card to cut out: only the card's crop fails, with the note.
    Uncropped { note: String },
}

impl AgentAnswer {
    fn task(&self) -> AgentTask {
        match self {
            AgentAnswer::Identified { .. } | AgentAnswer::Unidentified { .. } => {
                AgentTask::Identify
            }
            AgentAnswer::Priced { .. }
            | AgentAnswer::Kept { .. }
            | AgentAnswer::Unpriced { .. } => AgentTask::Price,
            AgentAnswer::Graded { .. } | AgentAnswer::NoCard { .. } => AgentTask::Grade,
            AgentAnswer::Cropped { .. } | AgentAnswer::Uncropped { .. } => AgentTask::Crop,
        }
    }
}

struct AgentWait {
    session_id: String,
    task: AgentTask,
    answer: tokio::sync::oneshot::Sender<AgentAnswer>,
}

/// The confidence of a card an AI agent identified (it has no match distance).
pub const AGENT_CONFIDENCE: &str = "agent";
/// The confidence of a card an LLM service identified.
pub const LLM_CONFIDENCE: &str = "llm";
/// Questions to an LLM service in flight at once: an answer takes seconds, and new accounts may ask about 50 a minute.
const LLM_AT_ONCE: usize = 4;
/// Cards of an agent session offered at once: the agent reads several per call.
const AGENT_BATCH: usize = 10;
/// eBay searches of one session in flight at once.
const EBAY_AT_ONCE: usize = 3;
/// Why an eBay job can't start for a session now.
const SESSION_RUNS: &str = "wait until the session has finished";
const EBAY_BUSY: &str = "eBay is still busy with this session";

/// What a run's cards share, each with room for so many at once. A card takes a place in a lane only for the
/// part of its pass that needs it, so cards overlap: one is priced while the next is identified, instead of each
/// holding a worker until its last stage is done. An AI agent has no lane: any number of cards may wait for one.
struct Lanes {
    /// Calls to the Ximilar API: Settings' parallel requests.
    api: Arc<Semaphore>,
    /// The model on this computer reads one thing at a time.
    local: Arc<Semaphore>,
    ebay: Arc<Semaphore>,
    llm: Arc<Semaphore>,
    /// The session's LLM service, as it was set up when the run began.
    llm_client: Option<LlmClient>,
    paused: watch::Receiver<bool>,
}

impl Lanes {
    /// A place in `lane`, once there is one and the session isn't paused: a paused session starts nothing new,
    /// also not the next stage of a card it had begun.
    async fn take(
        &self,
        lane: &Arc<Semaphore>,
        cancel: &CancellationToken,
    ) -> Result<tokio::sync::OwnedSemaphorePermit> {
        let mut paused = self.paused.clone();
        loop {
            while *paused.borrow() {
                tokio::select! {
                    changed = paused.changed() => if changed.is_err() { break },
                    _ = cancel.cancelled() => return Err(ApiError::Cancelled.into()),
                }
            }
            let place = tokio::select! {
                p = lane.clone().acquire_owned() => p.map_err(|e| Error::msg(e.to_string()))?,
                _ = cancel.cancelled() => return Err(ApiError::Cancelled.into()),
            };
            // Paused while it waited for the place: back in line.
            if !*paused.borrow() || paused.has_changed().is_err() {
                return Ok(place);
            }
        }
    }
}

/// How many cards may be in the first stage of their pass at once: what that stage's engine takes.
fn starts_at_once(o: &SessionOptions, api: usize) -> usize {
    match o.pass().first() {
        Some(Stage::Identify) if o.agent() => AGENT_BATCH,
        Some(Stage::Grade) if o.grades_by_agent() => AGENT_BATCH,
        Some(Stage::Crop) if o.crops_by_agent() => AGENT_BATCH,
        Some(Stage::Identify) if o.identifies_locally() => 1,
        Some(Stage::Grade) if o.grades_locally() => 1,
        Some(Stage::Crop) if o.crops_locally() => 1,
        Some(Stage::Identify) if o.identifies_by_llm() => LLM_AT_ONCE,
        Some(Stage::Grade) if o.grades_by_llm() => LLM_AT_ONCE,
        Some(Stage::Crop) if o.crops_by_llm() => LLM_AT_ONCE,
        _ => api,
    }
}

/// Listings searched for a card the local model prices: every ten are one more question to it, and eBay's best
/// matches come first.
const LOCAL_LISTINGS: u32 = 30;

impl Runner {
    pub fn new(
        app: Option<AppHandle>,
        events: Arc<dyn EventSink>,
        db: Db,
        settings: Arc<SettingsStore>,
        data_dir: PathBuf,
    ) -> Arc<Self> {
        let local = Arc::new(LocalModels::new(data_dir.join("models")));
        local.set_device(Device::from_setting(&settings.get().local_device));
        Arc::new(Runner {
            app,
            events,
            db,
            settings,
            runs: Mutex::new(HashMap::new()),
            syncs: Mutex::new(HashMap::new()),
            ebay_jobs: Mutex::new(HashMap::new()),
            exports: Mutex::new(HashMap::new()),
            ebay: EbayAuth::default(),
            local,
            agent_waits: Mutex::new(HashMap::new()),
            data_dir,
        })
    }

    pub fn session_dir(&self, id: &str) -> PathBuf {
        self.data_dir.join("sessions").join(id)
    }

    pub fn client(&self) -> Result<XimilarClient> {
        let settings = self.settings.get();
        let token = self.settings.token().ok_or(ApiError::NoToken)?;
        Ok(XimilarClient::new(
            &settings.api_base_url,
            &token,
            settings.workspace,
        )?)
    }

    /// The LLM service a session asks, with the user's key for it and the session's model (else Settings').
    pub fn llm(&self, options: &SessionOptions) -> Result<LlmClient> {
        let service = options.llm_service;
        let settings = self.settings.get().llm;
        let key = self
            .settings
            .secret(Secret::LlmKey(service))
            .ok_or(ApiError::NoLlmKey(service))?;
        let model = match options.llm_model.trim() {
            "" => settings.model(service),
            model => model,
        };
        Ok(LlmClient::new(service, model, &key, &settings.api_base)?)
    }

    pub fn emit_session(&self, id: &str) {
        if let Ok(session) = self.db.session(id) {
            self.events.session(session);
        }
    }

    pub fn emit_session_deleted(&self, id: &str) {
        self.events.session_deleted(id);
    }

    pub fn emit_item(&self, id: i64) {
        if let Ok(item) = self.db.item_summary(id) {
            self.events.item(item);
        }
    }

    /// Makes candidate `index` (into the stored response's alternatives) the item's match, and sends the
    /// correction to Cards Cloud when the session has a remote copy.
    pub fn pick_match(
        self: &Arc<Self>,
        item_id: i64,
        index: usize,
        by: &Reviewer,
    ) -> Result<ItemDetail> {
        let item = self.db.item(item_id)?;
        if !matches!(item.summary.status, ItemStatus::Done | ItemStatus::Grading) {
            return Err(Error::Msg("this card hasn't been identified yet".into()));
        }
        let mut raw = item
            .recognition
            .clone()
            .ok_or_else(|| Error::Msg("this card has no identification".into()))?;
        recognition::select_alternative(&mut raw["response"], index).map_err(Error::Msg)?;
        let endpoint = recognition::Endpoint::of_raw(&raw);
        let parsed = recognition::parse(endpoint, &raw["response"]);
        self.db.save_pick(
            item_id,
            &parsed.card,
            parsed.confidence.as_deref(),
            parsed.distance,
            parsed.price,
            &raw,
            by,
        )?;
        self.emit_item(item_id);
        self.emit_session(&item.summary.session_id);
        self.push_corrections(&item.summary.session_id)?;
        self.db.item(item_id)
    }

    /// Saves the fields, price, notes and location the user typed for a card. The card fields and price
    /// are kept only once it is identified; a correction reaches Cards Cloud like a pick.
    pub fn edit_item(
        self: &Arc<Self>,
        item_id: i64,
        edit: ItemEdit,
        by: &Reviewer,
    ) -> Result<ItemDetail> {
        let session_id = self.save_edit(item_id, edit, by)?;
        self.emit_item(item_id);
        self.emit_session(&session_id);
        self.push_corrections(&session_id)?;
        self.db.item(item_id)
    }

    /// The same for many cards at once (a text added to each: `ebay::title::apply`), with their sessions told
    /// and their corrections sent once, not once per card. Returns how many were saved.
    pub fn edit_items(
        self: &Arc<Self>,
        edits: Vec<(i64, ItemEdit)>,
        by: &Reviewer,
    ) -> Result<usize> {
        let mut sessions: Vec<String> = Vec::new();
        let mut saved = 0;
        for (item_id, edit) in edits {
            let session_id = self.save_edit(item_id, edit, by)?;
            self.emit_item(item_id);
            saved += 1;
            if !sessions.contains(&session_id) {
                sessions.push(session_id);
            }
        }
        for session_id in &sessions {
            self.emit_session(session_id);
            self.push_corrections(session_id)?;
        }
        Ok(saved)
    }

    /// The title templates of a session's cards: the user's, led by the one the session chose.
    pub fn titles(&self, session_id: &str) -> Vec<TitleTemplate> {
        let chosen = self
            .db
            .session(session_id)
            .map(|s| s.options.title_template)
            .unwrap_or_default();
        title::for_session(&self.settings.get().titles, &chosen)
    }

    /// Checks and stores one card's edit; returns its session.
    fn save_edit(&self, item_id: i64, mut edit: ItemEdit, by: &Reviewer) -> Result<String> {
        let before = self.db.item_summary(item_id)?;
        if let Some(p) = edit.price {
            if !p.is_finite() || p < 0.0 {
                return Err(Error::Msg("the price must be a positive number".into()));
            }
        }
        if matches!(before.status, ItemStatus::Done | ItemStatus::Grading) {
            edit.card.trim();
            edit.title = edit.title.split_whitespace().collect::<Vec<_>>().join(" ");
            if edit.title.chars().count() > MAX_TITLE {
                return Err(Error::Msg(format!(
                    "the title is {} characters long; a listing takes {MAX_TITLE}",
                    edit.title.chars().count()
                )));
            }
            let renamed = edit.card.name != before.card.name
                || edit.card.set_name != before.card.set_name
                || edit.card.card_number != before.card.card_number;
            // The full name repeats the others; one left as it was would still name the old card.
            if renamed && edit.card.full_name == before.card.full_name {
                edit.card.full_name = edit.card.composed_full_name();
            }
        } else {
            edit.card = before.card.clone();
            edit.price = before.price;
            edit.title = before.title.clone();
        }
        edit.notes = edit.notes.trim().to_string();
        edit.location = edit.location.trim().to_string();
        // An agent that finds a card misread often searches eBay for the card it sees and corrects the fields
        // after: those listings are of the corrected card.
        let keep_market = self
            .db
            .item(item_id)?
            .market
            .is_some_and(|m| !crate::ebay::browse::searched_from(&before, &m));
        self.db.save_edit(item_id, &edit, by, keep_market)?;
        Ok(before.session_id)
    }

    /// Turns a card's images upright (Ximilar found the front upside down): its thumbnail and previews, which
    /// the app shows and exports upload, and scans cardloader made. The back turns too unless Ximilar read it
    /// upright. Images in the user's folders stay as they are.
    pub fn turn_item(&self, item_id: i64) -> Result<ItemDetail> {
        let item = self.db.item(item_id)?;
        let s = &item.summary;
        if s.status == ItemStatus::Recognizing {
            return Err(Error::msg("wait until the card has been analysed"));
        }
        // An agent is finding its corners on the picture as it is now.
        if matches!(self.agent_waits.lock().unwrap().get(&item_id), Some(w) if w.task == AgentTask::Crop)
        {
            return Err(Error::msg("wait until the card has been cropped"));
        }
        let preview = item
            .preview_path
            .clone()
            .ok_or_else(|| Error::msg("this card has no image"))?;
        let dir = self.session_dir(&s.session_id);
        let stem = uuid::Uuid::new_v4().simple().to_string();
        let preview = PathBuf::from(preview);
        let thumbs = preview
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or(dir.join("thumbs"));
        let (thumb, new_preview) = imaging::turned_derivatives(&preview, &thumbs, &stem)?;
        let mut raw = item.recognition.clone().unwrap_or(Value::Null);
        // A card fed upside down (through a duplex scanner, or photographed so) has its back upside down too.
        // Only a back Ximilar read and found upright stays as it is.
        let back_turns = recognition::back_rotation(&raw["response"])
            .is_none_or(|tag| tag == "rotated_upside_down");
        let back_preview = item
            .back_preview_path
            .as_deref()
            .filter(|_| back_turns)
            .map(|p| imaging::turned_preview(Path::new(p), &thumbs, &stem))
            .transpose()?;
        let mut scans = vec![s.front_path.as_str()];
        if back_preview.is_some() {
            scans.extend(s.back_path.as_deref());
        }
        for scan in scans.into_iter().map(Path::new) {
            if scan.as_os_str().is_empty() || !scan.starts_with(&dir) {
                tracing::info!("{} is the user's: not turned", scan.display());
            } else {
                imaging::rotate_file(scan, ScanRotation::UpsideDown)?;
            }
        }
        recognition::mark_upright(&mut raw["response"]);
        self.db
            .save_turned(item_id, &thumb, &new_preview, back_preview.as_deref(), &raw)?;
        for old in [
            s.thumb_path.as_deref(),
            Some(preview.to_string_lossy().as_ref()),
            item.back_preview_path
                .as_deref()
                .filter(|_| back_preview.is_some()),
        ]
        .into_iter()
        .flatten()
        .map(PathBuf::from)
        .filter(|p| p.starts_with(&dir))
        {
            let _ = std::fs::remove_file(old);
        }
        self.emit_item(item_id);
        self.db.item(item_id)
    }

    /// Turns upright the cards among `ids` that Ximilar found upside down; returns how many turned and how many
    /// weren't upside down.
    pub fn turn_items(&self, ids: &[i64]) -> Result<(usize, usize)> {
        let (mut turned, mut skipped) = (0, 0);
        for &id in ids {
            let item = self.db.item(id)?;
            let response = item.recognition.as_ref().map(|r| &r["response"]);
            if response.and_then(recognition::rotation).as_deref() == Some("rotated_upside_down") {
                self.turn_item(id)?;
                turned += 1;
            } else {
                skipped += 1;
            }
        }
        Ok((turned, skipped))
    }

    /// Accepts the cards' matches (or takes that back); returns how many changed.
    pub fn review_items(
        &self,
        session_id: &str,
        ids: &[i64],
        reviewed: bool,
        by: &Reviewer,
    ) -> Result<usize> {
        let n = self.db.set_reviewed(session_id, ids, reviewed, by)?;
        self.emit_items(session_id, ids);
        Ok(n)
    }

    /// Puts the cards into a collection, or where they are kept (`None` = out of any); returns how many
    /// changed.
    pub fn group_items(&self, kind: GroupKind, ids: &[i64], group: Option<i64>) -> Result<usize> {
        let n = self.db.set_group(kind, ids, group)?;
        self.emit_each(ids);
        Ok(n)
    }

    /// Marks the cards sold; returns those that are sold now, as they were before.
    pub fn sell_items(&self, ids: &[i64], sale: &SaleInput) -> Result<Vec<ItemSummary>> {
        let sold = self.db.mark_sold(ids, sale)?;
        self.emit_each(ids);
        Ok(sold)
    }

    /// Takes the cards' sales back: they are in stock again. Returns how many changed.
    pub fn restock_items(&self, ids: &[i64]) -> Result<usize> {
        let n = self.db.restock(ids)?;
        self.emit_each(ids);
        Ok(n)
    }

    /// Sold cards were pulled from where they are kept, or with `picked: false` weren't yet.
    pub fn pick_items(&self, ids: &[i64], picked: bool) -> Result<usize> {
        let n = self.db.set_picked(ids, picked)?;
        self.emit_each(ids);
        Ok(n)
    }

    /// Cards of any sessions changed in a way their sessions' counts don't show.
    fn emit_each(&self, ids: &[i64]) {
        for &id in ids {
            self.emit_item(id);
        }
    }

    fn emit_items(&self, session_id: &str, ids: &[i64]) {
        for &id in ids {
            self.emit_item(id);
        }
        self.emit_session(session_id);
    }

    /// Deletes cards from a stopped session with the files cardloader made for them (never the scans or the
    /// user's images). Their Cards Cloud rows stay.
    pub fn delete_items(&self, session_id: &str, ids: &[i64]) -> Result<usize> {
        if self.is_running(session_id) {
            return Err(Error::msg("stop the session before deleting cards"));
        }
        if self.ebay_job(session_id).is_some() {
            return Err(Error::msg("wait until the eBay job has finished"));
        }
        for &id in ids {
            let Ok(item) = self.db.item_summary(id) else {
                continue;
            };
            let on_ebay = item.ebay.as_ref().and_then(|e| e.status);
            if matches!(
                on_ebay,
                Some(EbayStatus::Draft | EbayStatus::Scheduled | EbayStatus::Listed)
            ) {
                return Err(Error::msg(format!(
                    "card {} is on eBay — remove it from eBay first",
                    item.seq
                )));
            }
        }
        let deleted = self.db.delete_items(session_id, ids)?;
        let dir = self.session_dir(session_id);
        for item in &deleted {
            let s = &item.summary;
            let own = [&s.thumb_path, &item.preview_path, &item.back_preview_path]
                .into_iter()
                .flatten()
                .chain(&item.grading_images);
            for path in own.map(PathBuf::from).filter(|p| p.starts_with(&dir)) {
                let _ = std::fs::remove_file(path);
            }
        }
        self.emit_session(session_id);
        Ok(deleted.len())
    }

    /// Sends picks and edits to the session's Cards Cloud copy, if it has one, in the background.
    fn push_corrections(self: &Arc<Self>, session_id: &str) -> Result<()> {
        if self.db.session(session_id)?.remote_session_id.is_some() {
            if let Ok(client) = self.client() {
                tauri::async_runtime::spawn(crate::sync::push_picks_now(
                    self.clone(),
                    session_id.to_string(),
                    client,
                ));
            }
        }
        Ok(())
    }

    /// Waits (a few seconds at most) until the session's run and sync have ended, e.g. after `stop`.
    pub async fn wait_idle(&self, id: &str) {
        let started = std::time::Instant::now();
        while (self.is_running(id)
            || self.syncs.lock().unwrap().contains_key(id)
            || self.ebay_jobs.lock().unwrap().contains_key(id))
            && started.elapsed() < Duration::from_secs(10)
        {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Gives the Cards Cloud copy the session's current name, in the background.
    pub fn push_remote_name(self: &Arc<Self>, id: &str) {
        let Ok(session) = self.db.session(id) else {
            return;
        };
        let (Some(remote), Ok(client)) = (session.remote_session_id, self.client()) else {
            return;
        };
        let runner = self.clone();
        let id = id.to_string();
        tauri::async_runtime::spawn(async move {
            let api = crate::ximilar::cards_cloud::CardsCloudApi::new(client);
            match api.rename(&remote, &session.name).await {
                Err(e) if e.status() != Some(404) => {
                    let why = format!("could not rename the Cards Cloud copy: {e}");
                    let _ = runner.db.set_remote(&id, None, Some(&why));
                    runner.emit_session(&id);
                }
                _ => {}
            }
        });
    }

    pub fn is_running(&self, id: &str) -> bool {
        self.runs.lock().unwrap().contains_key(id)
    }

    /// Starts the session, or resumes it when paused.
    pub fn start(self: &Arc<Self>, id: &str) -> Result<()> {
        self.start_run(id, true)
    }

    /// What a run with these options needs and doesn't have: the local model downloaded, the LLM service's key, the
    /// eBay keyset.
    pub fn can_run(&self, options: &SessionOptions) -> Result<()> {
        if options.uses_local() && !self.local.is_ready(&options.local_model) {
            return Err(Error::msg(
                "the local model isn't downloaded — download it in Settings, or use Ximilar",
            ));
        }
        if options.uses_llm() {
            self.llm(options)?;
        }
        if options.uses_ebay() && !crate::ebay::browse::available(&self.settings) {
            return Err(Error::msg(
                "eBay prices need your eBay keyset — add it in Settings → Selling, or price the cards another way",
            ));
        }
        Ok(())
    }

    /// Analyses the session's queued cards (e.g. ones to analyse again) without reading its source: no new
    /// scan, no new files from the folder.
    pub fn analyse_queued(self: &Arc<Self>, id: &str) -> Result<()> {
        self.start_run(id, false)
    }

    fn start_run(self: &Arc<Self>, id: &str, read_source: bool) -> Result<()> {
        let mut runs = self.runs.lock().unwrap();
        if let Some(run) = runs.get(id) {
            run.paused.send_replace(false);
            self.db
                .set_session_status(id, SessionStatus::Running, None)?;
            self.emit_session(id);
            return Ok(());
        }
        let mut session = self.db.session(id)?;
        if session.source_kind == SourceKind::Scanner {
            let options = with_scanner(&session.options, &self.settings.get().scan);
            if options != session.options {
                self.db
                    .update_session_meta(id, &session.name, session.id_mode, &options)?;
                session.options = options;
            }
        }
        self.can_run(&session.options)?;
        // A local or agent session may need no Ximilar API at all (unless jobs started earlier are still out).
        let needs_api = session.options.uses_api() || !self.db.jobs(id)?.is_empty();
        let client = match self.client() {
            Ok(client) => Some(client),
            Err(_) if !needs_api => None,
            Err(e) => return Err(e),
        };
        let (paused, paused_rx) = watch::channel(false);
        let cancel = CancellationToken::new();
        runs.insert(
            id.to_string(),
            RunControl {
                paused,
                cancel: cancel.clone(),
            },
        );
        drop(runs);

        self.db
            .set_session_status(id, SessionStatus::Running, None)?;
        self.emit_session(id);
        let runner = self.clone();
        tauri::async_runtime::spawn(async move {
            let id = session.id.clone();
            let outcome = runner
                .clone()
                .run(session, client, read_source, paused_rx, cancel.clone())
                .await;
            runner.runs.lock().unwrap().remove(&id);
            let (status, error) = match outcome {
                Ok(error) if cancel.is_cancelled() => (SessionStatus::Stopped, error),
                Ok(error) => (SessionStatus::Completed, error),
                Err(e) => (SessionStatus::Failed, Some(e.to_string())),
            };
            let _ = runner.db.set_session_status(&id, status, error.as_deref());
            runner.emit_session(&id);
            if status != SessionStatus::Stopped {
                if let Ok(session) = runner.db.session(&id) {
                    runner
                        .events
                        .finished(&session, &runner.settings.get().language);
                }
            }
        });
        Ok(())
    }

    pub fn pause(&self, id: &str) -> Result<()> {
        self.pause_with_error(id, None)
    }

    /// Pauses the session and says why on it (Resume clears it).
    fn pause_with(&self, id: &str, why: &str) -> Result<()> {
        self.pause_with_error(id, Some(why))
    }

    fn pause_with_error(&self, id: &str, why: Option<&str>) -> Result<()> {
        if let Some(run) = self.runs.lock().unwrap().get(id) {
            run.paused.send_replace(true);
            self.db.set_session_status(id, SessionStatus::Paused, why)?;
            self.emit_session(id);
        }
        Ok(())
    }

    pub fn stop(&self, id: &str) -> Result<()> {
        if let Some(run) = self.runs.lock().unwrap().get(id) {
            run.cancel.cancel();
        } else {
            // Paused after a restart: nothing runs, just mark it.
            let session = self.db.session(id)?;
            if matches!(
                session.status,
                SessionStatus::Paused | SessionStatus::Running
            ) {
                self.db
                    .set_session_status(id, SessionStatus::Stopped, None)?;
                self.emit_session(id);
            }
        }
        if let Some(sync) = self.syncs.lock().unwrap().get(id) {
            sync.cancel();
        }
        self.ebay_cancel(id);
        Ok(())
    }

    /// Starts an eBay job for a session that isn't running. A refresh while another job runs is skipped
    /// (`false`); any other job waits for its turn by failing.
    pub fn ebay_start(self: &Arc<Self>, id: &str, job: Job) -> Result<bool> {
        if self.is_running(id) {
            return Err(Error::msg(SESSION_RUNS));
        }
        let mut jobs = self.ebay_jobs.lock().unwrap();
        if jobs.contains_key(id) {
            return match job {
                Job::Refresh { .. } => Ok(false),
                _ => Err(Error::msg(EBAY_BUSY)),
            };
        }
        let cancel = CancellationToken::new();
        jobs.insert(
            id.to_string(),
            EbayJob {
                cancel: cancel.clone(),
                progress: EbayProgress {
                    session_id: id.to_string(),
                    running: true,
                    ..Default::default()
                },
            },
        );
        drop(jobs);
        let runner = self.clone();
        let id = id.to_string();
        tauri::async_runtime::spawn(async move {
            crate::ebay::sync::run(runner.clone(), id.clone(), job, cancel).await;
            let done = runner.ebay_jobs.lock().unwrap().remove(&id);
            if let Some(job) = done {
                runner.events.ebay(&EbayProgress {
                    running: false,
                    ..job.progress
                });
            }
        });
        Ok(true)
    }

    /// Whether an eBay job could start for the session now, else why not (`ebay_start` says the same).
    pub fn ebay_free(&self, id: &str) -> Result<()> {
        if self.is_running(id) {
            return Err(Error::msg(SESSION_RUNS));
        }
        match self.ebay_jobs.lock().unwrap().contains_key(id) {
            true => Err(Error::msg(EBAY_BUSY)),
            false => Ok(()),
        }
    }

    /// Every session's running eBay job.
    pub fn ebay_running(&self) -> Vec<EbayProgress> {
        let jobs = self.ebay_jobs.lock().unwrap();
        jobs.values().map(|j| j.progress.clone()).collect()
    }

    pub fn ebay_cancel(&self, id: &str) {
        if let Some(job) = self.ebay_jobs.lock().unwrap().get(id) {
            job.cancel.cancel();
        }
    }

    /// The session's running eBay job.
    pub fn ebay_job(&self, id: &str) -> Option<EbayProgress> {
        self.ebay_jobs
            .lock()
            .unwrap()
            .get(id)
            .map(|j| j.progress.clone())
    }

    pub fn ebay_progress(&self, progress: &EbayProgress) {
        if let Some(job) = self.ebay_jobs.lock().unwrap().get_mut(&progress.session_id) {
            job.progress = progress.clone();
        }
        self.events.ebay(progress);
    }

    pub fn stop_all(&self) {
        for run in self.runs.lock().unwrap().values() {
            run.cancel.cancel();
        }
    }

    /// Whether a run, sync, eBay job or export is under way; an update waits for them.
    pub fn busy(&self) -> bool {
        !self.runs.lock().unwrap().is_empty()
            || !self.syncs.lock().unwrap().is_empty()
            || !self.ebay_jobs.lock().unwrap().is_empty()
            || !self.exports.lock().unwrap().is_empty()
    }

    /// Mirrors the session to Cards Cloud once (for sessions not currently running), unless already syncing.
    pub fn sync_now(self: &Arc<Self>, id: &str) -> Result<()> {
        if self.is_running(id) || self.syncs.lock().unwrap().contains_key(id) {
            return Ok(());
        }
        let client = self.client()?;
        let cancel = CancellationToken::new();
        self.syncs
            .lock()
            .unwrap()
            .insert(id.to_string(), cancel.clone());
        let close = self.db.session(id)?.status == SessionStatus::Completed;
        let (tx, finished) = watch::channel(Some(close));
        let runner = self.clone();
        let id = id.to_string();
        tauri::async_runtime::spawn(async move {
            crate::sync::run(runner.clone(), id.clone(), client, finished, cancel).await;
            // Held until here: with the sender gone, `finished.changed()` returns at once and the retries don't wait.
            drop(tx);
            runner.syncs.lock().unwrap().remove(&id);
            runner.emit_session(&id);
        });
        Ok(())
    }

    /// The session's main loop. Returns a non-fatal error message to keep on the session (e.g. a
    /// scanner error after some cards were scanned).
    async fn run(
        self: Arc<Self>,
        session: Session,
        client: Option<XimilarClient>,
        read_source: bool,
        mut paused: watch::Receiver<bool>,
        cancel: CancellationToken,
    ) -> Result<Option<String>> {
        let id = session.id.clone();
        let api_at_once = {
            let max = crate::settings::MAX_CONCURRENCY;
            self.settings.get().concurrency.clamp(1, max) as usize
        };
        let lanes = Arc::new(Lanes {
            api: Arc::new(Semaphore::new(api_at_once)),
            local: Arc::new(Semaphore::new(1)),
            ebay: Arc::new(Semaphore::new(EBAY_AT_ONCE)),
            llm: Arc::new(Semaphore::new(LLM_AT_ONCE)),
            llm_client: session
                .options
                .uses_llm()
                .then(|| self.llm(&session.options))
                .transpose()?,
            paused: paused.clone(),
        });

        let (finished_tx, finished_rx) = watch::channel(None);
        let sync_task = client
            .clone()
            // Only identified cards go to Cards Cloud.
            .filter(|_| session.options.sync_remote && session.options.identifies())
            .map(|client| {
                tokio::spawn(crate::sync::run(
                    self.clone(),
                    id.clone(),
                    client,
                    finished_rx.clone(),
                    CancellationToken::new(),
                ))
            });

        // Ingest.
        let new_items = Arc::new(Notify::new());
        let (unit_tx, unit_rx) = mpsc::channel::<Unit>(8);
        let source_task = {
            let runner = self.clone();
            let session = session.clone();
            let cancel = cancel.clone();
            let client = client.clone();
            tokio::spawn(async move {
                if !read_source {
                    return Ok(());
                }
                runner
                    .source(&session, client.as_ref(), unit_tx, cancel)
                    .await
            })
        };
        let ingest_task = {
            let runner = self.clone();
            let notify = new_items.clone();
            let id = id.clone();
            // Scans are named scan_0001… in every session, so only other files are keyed by name.
            let keyed = session.source_kind != SourceKind::Scanner;
            tokio::spawn(async move { runner.ingest(&id, keyed, unit_rx, notify).await })
        };

        // Ximilar's grading and crop results arrive independently of the dispatcher.
        let (dispatch_done_tx, dispatch_done_rx) = watch::channel(false);
        let has_jobs = session.options.grades_by_ximilar() || session.options.crops_by_ximilar();
        let poller = client
            .clone()
            .filter(|_| has_jobs || !self.db.jobs(&id).unwrap_or_default().is_empty())
            .map(|client| {
                tokio::spawn(self.clone().poll_grading(
                    session.clone(),
                    client,
                    dispatch_done_rx,
                    cancel.clone(),
                ))
            });

        // Dispatch. A card is started when its first stage has room, and gives the start back when that stage is
        // done: the next card is identified while this one goes on to its prices, grade or crop.
        let semaphore = Arc::new(Semaphore::new(starts_at_once(
            &session.options,
            api_at_once,
        )));
        let mut workers: JoinSet<Option<String>> = JoinSet::new();
        let mut fatal: Option<String> = None;
        let mut ingest_task = Some(ingest_task);
        let mut ingest_result: Option<Result<()>> = None;
        loop {
            while let Some(done) = workers.try_join_next() {
                if let Ok(Some(err)) = done {
                    fatal.get_or_insert(err);
                }
            }
            if fatal.is_some() {
                cancel.cancel();
            }
            if cancel.is_cancelled() {
                break;
            }
            if *paused.borrow() {
                tokio::select! {
                    _ = paused.changed() => {},
                    _ = cancel.cancelled() => {},
                }
                continue;
            }
            let permit = tokio::select! {
                p = semaphore.clone().acquire_owned() => p.expect("semaphore open"),
                _ = cancel.cancelled() => break,
            };
            match self.db.claim_next(&id)? {
                Some(item_id) => {
                    let runner = self.clone();
                    let session = session.clone();
                    let client = client.clone();
                    let cancel = cancel.clone();
                    let lanes = lanes.clone();
                    workers.spawn(async move {
                        runner
                            .process(&session, client.as_ref(), item_id, &lanes, permit, &cancel)
                            .await
                    });
                }
                None => {
                    drop(permit);
                    if let Some(task) = ingest_task.as_mut() {
                        if task.is_finished() {
                            ingest_result =
                                Some(ingest_task.take().unwrap().await.unwrap_or(Ok(())));
                            continue; // one more look: the last units may have just been queued
                        }
                    } else if workers.is_empty() {
                        break;
                    } else {
                        // A card in progress may come back to the queue (no connection): wait for it.
                        if let Some(Ok(Some(err))) = workers.join_next().await {
                            fatal.get_or_insert(err);
                        }
                        continue;
                    }
                    tokio::select! {
                        _ = new_items.notified() => {},
                        _ = tokio::time::sleep(Duration::from_millis(500)) => {},
                        _ = cancel.cancelled() => {},
                    }
                }
            }
        }
        while let Some(done) = workers.join_next().await {
            if let Ok(Some(err)) = done {
                fatal.get_or_insert(err);
            }
        }
        dispatch_done_tx.send_replace(true);
        if let Some(poller) = poller {
            let _ = poller.await;
        }
        let source_result = source_task.await.unwrap_or(Ok(()));
        // The source has ended (it held the only sender), so ingest ends once it has stored the units sent: a
        // scanner's pages would have no other way in. They stay queued; a stopped run analyses nothing more.
        if let Some(task) = ingest_task {
            ingest_result = Some(task.await.unwrap_or(Ok(())));
        }

        // The remote session is closed only when the run completed.
        let completed = fatal.is_none() && !cancel.is_cancelled();
        finished_tx.send_replace(Some(completed));
        if let Some(task) = sync_task {
            let _ = task.await;
        }
        match (fatal, source_result, ingest_result) {
            (Some(e), _, _) => Err(Error::msg(e)),
            (None, Err(e), _) | (None, _, Some(Err(e))) => Ok(Some(e.to_string())),
            _ => Ok(None),
        }
    }

    async fn source(
        &self,
        session: &Session,
        client: Option<&XimilarClient>,
        tx: mpsc::Sender<Unit>,
        cancel: CancellationToken,
    ) -> Result<()> {
        let mut known = self.db.known_paths(&session.id)?;
        let pairing = session.options.pairing;
        // A session linked to Cards Cloud (e.g. continued from another computer) skips the files whose
        // cards are there already.
        if let (Some(remote), Some(client), SourceKind::Folder | SourceKind::WatchFolder) =
            (&session.remote_session_id, client, session.source_kind)
        {
            match CardsCloudApi::new(client.clone()).event_ids(remote).await {
                Ok(keys) => {
                    let dir = Path::new(&session.source_ref);
                    let skip = source::files_with_keys(dir, pairing, &keys)?;
                    tracing::info!(
                        "{} file(s) already in Cards Cloud session {remote}",
                        skip.len()
                    );
                    known.extend(skip);
                }
                // Without the list, a new session would analyse (and pay for) every card again.
                Err(e) if known.is_empty() => {
                    return Err(Error::msg(format!(
                        "could not read which cards the Cards Cloud session has: {e}"
                    )))
                }
                Err(e) => tracing::warn!("Cards Cloud rows of {remote} not read: {e}"),
            }
        }
        match session.source_kind {
            SourceKind::Folder => {
                source::folder(PathBuf::from(&session.source_ref), pairing, known, tx).await
            }
            SourceKind::WatchFolder => {
                source::watch_folder(
                    PathBuf::from(&session.source_ref),
                    pairing,
                    known,
                    tx,
                    cancel,
                )
                .await
            }
            SourceKind::Csv => source::csv(PathBuf::from(&session.source_ref), known, tx).await,
            SourceKind::Scanner => {
                let out = self.session_dir(&session.id).join("scans");
                let app = self
                    .app
                    .as_ref()
                    .ok_or_else(|| Error::msg("no scanner access"))?;
                source::scanner::scan(
                    app,
                    &session.source_ref,
                    &scan_settings(&session.options),
                    out,
                    pairing,
                    tx,
                    cancel,
                )
                .await
            }
        }
    }

    /// Stores the identified rows of a CSV as done cards, with thumbnails of their images when the files
    /// exist. Rows whose images are to be analysed (`reanalyze`) and image-only rows are left to the run.
    pub async fn import_rows(
        &self,
        session_id: &str,
        rows: Vec<CsvRow>,
        reanalyze: bool,
    ) -> Result<usize> {
        let thumbs = self.session_dir(session_id).join("thumbs");
        let mut imported = 0;
        for row in rows {
            if !row.has_card() || (reanalyze && row.front.is_some()) {
                continue;
            }
            let images = match &row.front {
                Some(front) if front.is_file() => {
                    let unit = Unit {
                        front: front.clone(),
                        back: row.back.clone().filter(|b| b.is_file()),
                    };
                    let dir = thumbs.clone();
                    tokio::task::spawn_blocking(move || derive_images(&unit, &dir))
                        .await
                        .map_err(|e| Error::msg(e.to_string()))??
                }
                _ => ItemImages::default(),
            };
            // An image that can't be read only costs the thumbnail; the card is still imported.
            let images = ItemImages {
                error: None,
                ..images
            };
            let grading = (row.grade.is_some() || row.condition.is_some()).then(|| {
                json!({"endpoint": "imported", "response": {"records": [
                    {"grades": {"final": row.grade, "condition": row.condition}}]}})
            });
            let path = |p: &Option<PathBuf>| p.as_ref().map(|p| p.to_string_lossy().into_owned());
            let id = self.db.insert_imported(
                session_id,
                &path(&row.front).unwrap_or_default(),
                path(&row.back).as_deref(),
                &images,
                row.id_type.as_deref().unwrap_or("tcg"),
                &row.card,
                row.distance,
                row.distance.map(recognition::tier),
                row.price,
                row.currency.as_deref(),
                row.grade,
                row.condition.as_deref(),
                grading.as_ref(),
                &row.title,
            )?;
            if !row.notes.is_empty() || !row.location.is_empty() {
                self.db.set_notes(id, &row.notes, &row.location)?;
            }
            imported += 1;
        }
        self.emit_session(session_id);
        Ok(imported)
    }

    /// A card whose picture couldn't be read when it came in has no preview: a file still being written, or
    /// broken and replaced since. Retrying it reads its files again, where it had failed on the missing preview
    /// for good; a file that still can't be read fails the card as it did the first time.
    async fn read_pictures_again(&self, session_id: &str, item: ItemDetail) -> Result<ItemDetail> {
        let s = &item.summary;
        let back = s.back_path.as_ref().filter(|b| !b.is_empty());
        let missing =
            item.preview_path.is_none() || (back.is_some() && item.back_preview_path.is_none());
        if !missing || s.front_path.is_empty() {
            return Ok(item);
        }
        let unit = Unit {
            front: PathBuf::from(&s.front_path),
            back: back.map(PathBuf::from),
        };
        let dir = self.session_dir(session_id).join("thumbs");
        let images = tokio::task::spawn_blocking(move || derive_images(&unit, &dir))
            .await
            .map_err(|e| Error::msg(e.to_string()))??;
        if let Some(e) = images.error {
            return Err(Error::msg(e));
        }
        self.db.save_pictures(s.id, &images)?;
        self.db.item(s.id)
    }

    /// Makes each unit's thumbnail and preview, then queues it.
    async fn ingest(
        &self,
        session_id: &str,
        keyed: bool,
        mut rx: mpsc::Receiver<Unit>,
        notify: Arc<Notify>,
    ) -> Result<()> {
        let thumbs = self.session_dir(session_id).join("thumbs");
        while let Some(unit) = rx.recv().await {
            let dir = thumbs.clone();
            let images =
                tokio::task::spawn_blocking(move || derive_images(&unit, &dir).map(|i| (unit, i)))
                    .await
                    .map_err(|e| Error::msg(e.to_string()))?;
            let (unit, images) = images?;
            let item_id = self.db.insert_item(
                session_id,
                &unit.front.to_string_lossy(),
                unit.back
                    .as_ref()
                    .map(|b| b.to_string_lossy().into_owned())
                    .as_deref(),
                &images,
                keyed.then(|| source::file_key(&unit.front)).as_deref(),
            )?;
            self.emit_item(item_id);
            self.emit_session(session_id);
            notify.notify_one();
        }
        Ok(())
    }

    /// Recognises one claimed item and, if the session grades, submits its grading job.
    /// Returns a message when the whole session must stop (bad token, no credits).
    async fn process(
        &self,
        session: &Session,
        client: Option<&XimilarClient>,
        item_id: i64,
        lanes: &Lanes,
        start: tokio::sync::OwnedSemaphorePermit,
        cancel: &CancellationToken,
    ) -> Option<String> {
        self.emit_item(item_id);
        let result = self
            .recognize_item(session, client, item_id, lanes, start, cancel)
            .await;
        let fatal = match result {
            Ok(()) => None,
            Err(Error::Api(ApiError::Cancelled)) => {
                let _ = self.db.set_item_status(item_id, ItemStatus::Queued, None);
                None
            }
            // Still failing after the retries: the connection (or the service) is down. Every other card would
            // fail the same way, so the session waits for the user instead.
            Err(Error::Api(e)) if e.failure() == Failure::Retry => {
                let _ = self.db.set_item_status(item_id, ItemStatus::Queued, None);
                let why = match &e {
                    ApiError::Llm(e) => format!(
                        "Paused: {} can’t answer now ({}). Resume in a while.",
                        e.service.name(),
                        e.detail
                    ),
                    e => format!(
                        "Paused: Ximilar can’t be reached ({e}). Resume when you are back online."
                    ),
                };
                let _ = self.pause_with(&session.id, &why);
                None
            }
            Err(Error::Api(e)) if e.failure() == Failure::Auth => {
                let _ = self.db.set_item_status(item_id, ItemStatus::Queued, None);
                Some(match &e {
                    ApiError::Llm(e) => format!(
                        "{} refused the request ({}) — check its API key, credit and model in Settings → LLM services",
                        e.service.name(),
                        e.detail
                    ),
                    ApiError::NoLlmKey(_) => e.to_string(),
                    e if e.status() == Some(402) => format!("Out of Ximilar credits ({e})"),
                    _ => format!("The Ximilar API refused the token ({e}) — check it in Settings"),
                })
            }
            Err(e) => {
                let _ = self
                    .db
                    .set_item_status(item_id, ItemStatus::Error, Some(&e.to_string()));
                None
            }
        };
        self.emit_item(item_id);
        self.emit_session(&session.id);
        fatal
    }

    /// Takes a claimed card through the stages its session has (`SessionOptions::stages`), from the stage it still
    /// owes when an earlier pass was cut short.
    async fn recognize_item(
        &self,
        session: &Session,
        client: Option<&XimilarClient>,
        item_id: i64,
        lanes: &Lanes,
        start: tokio::sync::OwnedSemaphorePermit,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item = self.db.item(item_id)?;
        // A card prices or grading were added to goes through those stages alone (`Db::add_stages`).
        let only = self.db.only_stages(item_id)?;
        let stages: Vec<Stage> = session
            .options
            .pass()
            .into_iter()
            .filter(|s| only.as_ref().is_none_or(|only| only.contains(s)))
            .collect();
        let owed = self.db.stage(item_id)?;
        // The start is for the first stage of a new pass. A card going on with one cut short waits where that
        // stage waits, and lets the next card start.
        let mut start = owed.is_none().then_some(start);
        let from = match owed {
            Some(owed) => session.options.resume(&stages, owed),
            // A pass from the start: nothing of an earlier one counts.
            None => {
                self.db.clear_jobs(item_id)?;
                0
            }
        };
        // Prices need no picture (a card imported from a CSV may have none); the other stages look at it.
        let item = if stages.iter().skip(from).any(|s| *s != Stage::Price) {
            self.read_pictures_again(&session.id, item).await?
        } else {
            item
        };
        for (n, stage) in stages.iter().copied().enumerate().skip(from) {
            if n > 0 {
                // Owed from here on, whatever cuts the pass short: a stop, no connection, the app quitting.
                self.db.set_stage(item_id, stage)?;
                self.emit_item(item_id);
            }
            let more = n + 1 < stages.len();
            let done = self
                .run_stage(stage, session, client, &item, more, lanes, cancel)
                .await;
            start.take();
            let Err(e) = done else {
                continue;
            };
            // A pass failing at its first stage is the card failing, and a call that may pass on a later run leaves
            // the card owing the stage: both are `process`'s to handle.
            if (n == 0 && owed.is_none()) || comes_back(&e) {
                return Err(e);
            }
            // A later stage that can't pass fails only that part of the card. What would follow isn't tried:
            // Analyse again redoes the card.
            let kind = match stage {
                Stage::Price => JobKind::Price,
                Stage::Crop => JobKind::Crop,
                Stage::Identify | Stage::Grade => JobKind::Grading,
            };
            self.db
                .fail_job(item_id, kind, &format!("{}: {e}", kind.as_str()))?;
            break;
        }
        self.db.finish_pass(item_id)
    }

    /// One stage of a card's pass, by what the session's options say does it. `more`: other stages follow.
    #[allow(clippy::too_many_arguments)]
    async fn run_stage(
        &self,
        stage: Stage,
        session: &Session,
        client: Option<&XimilarClient>,
        item: &ItemDetail,
        more: bool,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let o = &session.options;
        let api = || client.ok_or(ApiError::NoToken);
        // Each stage waits for room in the lane of what does it, and holds its place only while it does.
        match stage {
            Stage::Identify if o.agent() => {
                self.identify_by_agent(session, item, more, cancel).await
            }
            Stage::Identify if o.identifies_locally() => {
                let _place = lanes.take(&lanes.local, cancel).await?;
                self.identify_locally(session, item, more).await
            }
            Stage::Identify if o.identifies_by_llm() => {
                self.identify_by_llm(session, item, more, lanes, cancel)
                    .await
            }
            Stage::Identify => {
                let client = api()?;
                let _place = lanes.take(&lanes.api, cancel).await?;
                self.identify(session, client, item, more, cancel).await
            }
            Stage::Price if o.prices_by_agent() => {
                self.price_by_agent(session, item, lanes, cancel).await
            }
            Stage::Price if o.prices_locally() => {
                self.price_by_listings_locally(session, item, lanes, cancel)
                    .await
            }
            Stage::Price => self.price_on_ebay(session, item, lanes, cancel).await,
            Stage::Grade if o.grades_by_agent() => self.grade_by_agent(session, item, cancel).await,
            Stage::Grade if o.grades_locally() => {
                let _place = lanes.take(&lanes.local, cancel).await?;
                self.grade_locally(session, item).await
            }
            Stage::Grade if o.grades_by_llm() => {
                self.grade_by_llm(session, item, lanes, cancel).await
            }
            Stage::Grade => {
                let client = api()?;
                let _place = lanes.take(&lanes.api, cancel).await?;
                self.submit_grading(session, client, item, cancel).await
            }
            Stage::Crop if o.crops_by_agent() => self.crop_by_agent(session, item, cancel).await,
            Stage::Crop if o.crops_locally() => {
                let _place = lanes.take(&lanes.local, cancel).await?;
                self.crop_locally(session, item).await
            }
            Stage::Crop if o.crops_by_llm() => self.crop_by_llm(session, item, lanes, cancel).await,
            Stage::Crop => {
                let client = api()?;
                let _place = lanes.take(&lanes.api, cancel).await?;
                self.submit_crop(session, client, item, cancel).await
            }
        }
    }

    /// Identifies the card with the Ximilar API.
    async fn identify(
        &self,
        session: &Session,
        client: &XimilarClient,
        item: &ItemDetail,
        more: bool,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        let o = &session.options;
        let preview = item
            .preview_path
            .clone()
            .ok_or_else(|| Error::msg("no preview image"))?;
        let b64 = read_b64(PathBuf::from(&preview)).await?;
        let back = item.back_preview_path.as_ref().filter(|_| o.both_sides);
        let back_b64 = match back {
            Some(back) => Some(read_b64(PathBuf::from(back)).await?),
            None => None,
        };
        let skip_detection = if o.skip_detection {
            let size = |p: &str| image::image_dimensions(p).map_err(|e| Error::msg(e.to_string()));
            Some(recognition::ImageSizes {
                front: size(&preview)?,
                back: back.map(|b| size(b)).transpose()?,
            })
        } else {
            None
        };
        let opts = RecognitionOptions {
            price_stats: o.prices() == Prices::Ximilar,
            slab: o.slab,
            magic_ai: o.magic_ai,
            both_sides: o.both_sides,
            custom_endpoint: recognition::custom_path(&o.custom_endpoint),
            skip_detection,
            known_category: o.known_category,
            known_side: o.known_side,
            known_rotation: o.known_rotation,
            alphabet: Some(o.alphabet.clone()).filter(|a| !a.is_empty()),
            subcategory: Some(o.subcategory.clone()).filter(|s| !s.is_empty()),
            detects_type: false,
        };
        let (rec, raw, calls) = recognition::recognize(
            client,
            session.id_mode,
            &b64,
            back_b64.as_deref(),
            opts,
            cancel,
        )
        .await?;
        self.db.save_recognition(
            item_id,
            &rec.id_type,
            &rec.card,
            rec.confidence.as_deref(),
            rec.distance,
            rec.price,
            rec.slab.as_ref(),
            &raw,
            calls,
            identified(more),
        )
    }

    /// Offers the card to an AI agent and waits for its answer (`None`: the run stopped, and the card goes back to
    /// the queue).
    async fn wait_for_agent(
        &self,
        session: &Session,
        item_id: i64,
        task: AgentTask,
        cancel: &CancellationToken,
    ) -> Result<AgentAnswer> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.agent_waits.lock().unwrap().insert(
            item_id,
            AgentWait {
                session_id: session.id.clone(),
                task,
                answer: tx,
            },
        );
        // Off the list however the wait ends: answered, stopped, or this worker dropped.
        let _waiting = Waiting {
            waits: &self.agent_waits,
            item_id,
        };
        self.emit_item(item_id);
        // The session's counts too: its page says how many cards wait for the agent.
        self.emit_session(&session.id);
        let answer = tokio::select! {
            answer = rx => answer.ok(),
            _ = cancel.cancelled() => None,
        };
        answer.ok_or_else(|| ApiError::Cancelled.into())
    }

    /// Waits until an AI agent identifies the card over MCP (or the run stops: the card goes back to the queue).
    async fn identify_by_agent(
        &self,
        session: &Session,
        item: &ItemDetail,
        more: bool,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        let answer = self
            .wait_for_agent(session, item_id, AgentTask::Identify, cancel)
            .await?;
        let (id_type, card, certainty, note, title, slab) = match answer {
            AgentAnswer::Identified {
                id_type,
                card,
                certainty,
                note,
                title,
                slab,
            } => (id_type, card, certainty, note, title, slab),
            AgentAnswer::Unidentified { note } => {
                return Err(Error::msg(format!("AI agent: {}", note.trim())))
            }
            _ => return Err(Error::msg("AI agent: no identification")),
        };
        let raw =
            json!({"endpoint": "agent", "certainty": certainty, "note": note, "response": card});
        self.db.save_recognition(
            item_id,
            &id_type,
            &card,
            Some(AGENT_CONFIDENCE),
            None,
            None,
            slab.as_ref(),
            &raw,
            0,
            identified(more),
        )?;
        if !title.is_empty() {
            self.db.save_title(item_id, &title)?;
        }
        Ok(())
    }

    /// Waits until an AI agent prices the identified card over MCP: with a price of its own, or (`ebay_agent`)
    /// by saying which of the eBay listings Cardloader found are the card.
    async fn price_by_agent(
        &self,
        session: &Session,
        item: &ItemDetail,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        if session.options.agent_picks_listings() {
            // Searched before the card waits, and again on every run: a card eBay can't be asked about (offline)
            // never shows as waiting, and the listings an agent is handed are never ones the user's own search
            // or ticks have changed since.
            let found = self
                .search_for_price(session, item_id, None, lanes, cancel)
                .await?;
            if found.listings.is_empty() {
                return Ok(());
            }
        }
        match self
            .wait_for_agent(session, item_id, AgentTask::Price, cancel)
            .await?
        {
            AgentAnswer::Priced {
                price,
                currency,
                note,
            } => {
                let note = note.trim();
                self.db.save_price(
                    item_id,
                    price,
                    &currency,
                    Some(note).filter(|n| !n.is_empty()),
                )?;
                self.emit_item(item_id);
                Ok(())
            }
            AgentAnswer::Kept { ids, note } => {
                let note = note.trim();
                let market = self.keep_ebay_listings(item_id, &ids, note)?;
                self.price_from(item_id, &market, Some(note).filter(|n| !n.is_empty()))
            }
            AgentAnswer::Unpriced { note } => Err(Error::msg(format!("AI agent: {}", note.trim()))),
            _ => Err(Error::msg("AI agent: no price")),
        }
    }

    /// Waits until an AI agent has rated the card's sides over MCP, and stores the grade or condition they make.
    async fn grade_by_agent(
        &self,
        session: &Session,
        item: &ItemDetail,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        match self
            .wait_for_agent(session, item_id, AgentTask::Grade, cancel)
            .await?
        {
            AgentAnswer::Graded {
                grading,
                mode,
                scale,
                note,
            } => {
                let raw = json!({
                    "endpoint": mode,
                    "engine": "agent",
                    "note": note.trim(),
                    // As for the local model's: exports read the condition on the scale it was given on.
                    "scale": scale,
                    "response": grading.raw,
                });
                self.db.save_grading(
                    item_id,
                    grading.grade,
                    grading.condition.as_deref(),
                    &raw,
                    &[],
                    None,
                )
            }
            AgentAnswer::NoCard { note } => Err(Error::msg(format!("AI agent: {}", note.trim()))),
            _ => Err(Error::msg("AI agent: no grade")),
        }
    }

    /// Waits until an AI agent says where the card is in its pictures, then cuts it out there.
    async fn crop_by_agent(
        &self,
        session: &Session,
        item: &ItemDetail,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        match self
            .wait_for_agent(session, item_id, AgentTask::Crop, cancel)
            .await?
        {
            AgentAnswer::Cropped { sides, note } => {
                // The card as it is now: the wait may have been long.
                let item = self.db.item(item_id)?;
                let by = json!({"engine": "agent", "note": note.trim()});
                self.cut_and_save(session, &item, sides, by).await
            }
            AgentAnswer::Uncropped { note } => {
                Err(Error::msg(format!("AI agent: {}", note.trim())))
            }
            _ => Err(Error::msg("AI agent: no corners")),
        }
    }

    /// Asks the on-device model where the card is in each of its pictures, then cuts it out there.
    async fn crop_locally(&self, session: &Session, item: &ItemDetail) -> Result<()> {
        let front = item
            .preview_path
            .clone()
            .unwrap_or_else(|| item.summary.front_path.clone());
        let back = item
            .back_preview_path
            .clone()
            .or_else(|| item.summary.back_path.clone());
        let shown: Vec<PathBuf> = [Some(front), back]
            .into_iter()
            .flatten()
            .map(PathBuf::from)
            .collect();
        let found = self
            .local
            .crop(&session.options.local_model, &shown)
            .await?;
        let sides = ["front", "back"].into_iter().zip(found.corners).collect();
        self.cut_and_save(session, item, sides, found.raw).await
    }

    /// Asks the session's LLM service one question about a card: its answer, with who gave it and what it took (kept in
    /// the card's record). The tokens count for the card whatever the answer is worth: the service bills them.
    async fn ask_llm(
        &self,
        item: &ItemDetail,
        question: &llm::Question<'_>,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<(Value, Value)> {
        let client = lanes
            .llm_client
            .as_ref()
            .ok_or_else(|| Error::msg("the session has no LLM service"))?;
        let _place = lanes.take(&lanes.llm, cancel).await?;
        let reply = client.ask(question, cancel).await?;
        let service = client.service();
        self.db
            .add_tokens(item.summary.id, reply.usage.input, reply.usage.output)?;
        self.emit_session(&item.summary.session_id);
        let answer = reply
            .answer
            .map_err(|why| Error::msg(format!("{}: {why}", service.name())))?;
        let by = json!({
            "engine": format!("llm/{}", service.as_str()),
            "model": reply.model,
            "usage": reply.usage,
            "answer": answer,
        });
        Ok((answer, by))
    }

    /// Identifies the card with the session's LLM service: no prices or alternatives.
    async fn identify_by_llm(
        &self,
        session: &Session,
        item: &ItemDetail,
        more: bool,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        let o = &session.options;
        // A comic is read off its cover.
        let back = o.both_sides && session.id_mode != IdMode::Comics;
        let pictures = llm_pictures(item, back, llm::tasks::IDENTIFY_EDGE).await?;
        let templates = self.titles(&session.id);
        let known = llm::tasks::Known {
            mode: session.id_mode,
            // Another kind's stays in the options when the kind is changed: Pokémon isn't said of sports cards.
            game: match session.id_mode {
                IdMode::Tcg if TCG_GAMES.contains(&&*o.subcategory) => &o.subcategory,
                IdMode::Sport if SPORTS.contains(&&*o.subcategory) => &o.subcategory,
                _ => "",
            },
            titles: o.writes_titles().then_some(templates.as_slice()),
        };
        let question = llm::tasks::identify(&known, &pictures);
        let (answer, by) = self.ask_llm(item, &question, lanes, cancel).await?;
        let found = llm::tasks::identified(&answer, &known)
            .map_err(|why| Error::msg(format!("{}: {why}", o.llm_service.name())))?;
        let raw = json!({
            "endpoint": by["engine"],
            "model": by["model"],
            "usage": by["usage"],
            "images": if pictures.len() > 1 { "front+back" } else { "front" },
            "certainty": found.certainty,
            "note": found.note,
            "answer": by["answer"],
            "response": found.card,
        });
        self.db.save_recognition(
            item_id,
            &found.id_type,
            &found.card,
            Some(LLM_CONFIDENCE),
            None,
            None,
            found.slab.as_ref(),
            &raw,
            0,
            identified(more),
        )?;
        if !found.title.is_empty() {
            self.db.save_title(item_id, &found.title)?;
        }
        Ok(())
    }

    /// Has the session's LLM service rate the card's sides, and stores the grade or condition they make.
    async fn grade_by_llm(
        &self,
        session: &Session,
        item: &ItemDetail,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let o = &session.options;
        let mode = o.grading_mode();
        let scale = crate::local::grade::scale(&o.condition_mode);
        // The card's centering is its front's.
        let back = mode != GradingMode::Centering;
        let pictures = llm_pictures(item, back, llm::tasks::GRADE_EDGE).await?;
        let question = llm::tasks::grade(mode, scale, &pictures);
        let (answer, mut raw) = self.ask_llm(item, &question, lanes, cancel).await?;
        let (grading, note) = llm::tasks::graded(&answer, mode, scale, pictures.len())
            .map_err(|why| Error::msg(format!("{}: {why}", o.llm_service.name())))?;
        raw["endpoint"] = json!(mode);
        raw["note"] = json!(note);
        // As for the local model's: exports read the condition on the scale it was given on.
        raw["scale"] = json!(scale.id);
        raw["response"] = grading.raw;
        self.db.save_grading(
            item.summary.id,
            grading.grade,
            grading.condition.as_deref(),
            &raw,
            &[],
            None,
        )
    }

    /// Has the session's LLM service find the card in its pictures, then cuts it out there.
    async fn crop_by_llm(
        &self,
        session: &Session,
        item: &ItemDetail,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let pictures = llm_pictures(item, true, llm::tasks::CROP_EDGE).await?;
        let question = llm::tasks::crop(&pictures);
        let (answer, mut by) = self.ask_llm(item, &question, lanes, cancel).await?;
        let (sides, note) = llm::tasks::corners(&answer, &pictures);
        by["note"] = json!(note);
        self.cut_and_save(session, item, sides, by).await
    }

    /// Cuts the card's sides out of its scans at the corners found on their previews, and saves the pictures as
    /// Ximilar's crops are saved. `by`: who found the corners and what it said, kept in the card's crop record.
    async fn cut_and_save(
        &self,
        session: &Session,
        item: &ItemDetail,
        sides: Vec<SideCorners>,
        mut by: Value,
    ) -> Result<()> {
        let sources: Vec<_> = sides
            .into_iter()
            .map(|(side, corners)| {
                let (scan, preview) = match side {
                    "back" => (
                        item.summary.back_path.clone(),
                        item.back_preview_path.clone(),
                    ),
                    _ => (
                        Some(item.summary.front_path.clone()),
                        item.preview_path.clone(),
                    ),
                };
                (side, corners, scan, preview)
            })
            .collect();
        let cuts = tokio::task::spawn_blocking(move || {
            sources
                .into_iter()
                .map(|(side, corners, scan, preview)| (side, cut_side(corners, scan, preview)))
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|e| Error::msg(e.to_string()))?;
        let mut records = Vec::new();
        let mut crops = Vec::new();
        for (side, cut) in cuts {
            match cut {
                Ok(cut) => {
                    // The corners as they were found: on the preview, whichever way up the scan is.
                    records.push(json!({
                        "_id": side,
                        "corners": cut.corners.points(),
                        "turned": cut.turned,
                        "_width": cut.picture.width(),
                        "_height": cut.picture.height(),
                    }));
                    crops.push((side.to_string(), Ok(Cropped::Picture(cut.picture))));
                }
                Err(why) => {
                    records.push(json!({"_id": side, "_status": {"text": why}}));
                    crops.push((side.to_string(), Err(why)));
                }
            }
        }
        by["endpoint"] = json!(CUT_ENDPOINT);
        by["response"] = json!({"records": records});
        self.save_crops(session, item, crops, &by).await
    }

    /// Prices the identified card from its active eBay listings: the median of those that are the card. A card
    /// eBay has no listings of keeps no price, which isn't an error.
    async fn price_on_ebay(
        &self,
        session: &Session,
        item: &ItemDetail,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        let market = self
            .search_for_price(session, item_id, None, lanes, cancel)
            .await?;
        self.price_from(item_id, &market, None)
    }

    /// Prices the identified card from the eBay listings the local model says are the card: the search finds
    /// lots, other parallels and other grades too, and the model keeps the card's own (`local::price`). None
    /// kept, like none found, is a card without a price.
    async fn price_by_listings_locally(
        &self,
        session: &Session,
        item: &ItemDetail,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let item_id = item.summary.id;
        let found = self
            .search_for_price(session, item_id, Some(LOCAL_LISTINGS), lanes, cancel)
            .await?;
        if found.listings.is_empty() {
            return Ok(());
        }
        // The card as it is now: `item` was read before this pass identified it.
        let card = self.db.item_summary(item_id)?;
        let model = &session.options.local_model;
        let verdicts = {
            let _place = lanes.take(&lanes.local, cancel).await?;
            self.local
                .pick_listings(model, &card, &found.listings)
                .await?
        };
        let kept: Vec<String> = found
            .listings
            .iter()
            .zip(&verdicts)
            .filter(|(_, kept)| **kept)
            .map(|(listing, _)| listing.id.clone())
            .collect();
        let note = format!(
            "The local model ({model}) kept {} of {} listings as this card.",
            kept.len(),
            found.listings.len()
        );
        let market = self.keep_ebay_listings(item_id, &kept, &note)?;
        self.price_from(item_id, &market, None)
    }

    /// The card's eBay listings for its price stage, on the session's eBay site (else Settings'), unless the run
    /// is stopped meanwhile.
    async fn search_for_price(
        &self,
        session: &Session,
        item_id: i64,
        limit: Option<u32>,
        lanes: &Lanes,
        cancel: &CancellationToken,
    ) -> Result<EbayMarket> {
        let _place = lanes.take(&lanes.ebay, cancel).await?;
        let site = Some(session.options.ebay_site.clone()).filter(|s| !s.trim().is_empty());
        tokio::select! {
            market = self.find_ebay_listings(item_id, None, false, limit, site) => market,
            _ = cancel.cancelled() => Err(ApiError::Cancelled.into()),
        }
    }

    /// The card's price is the median of its listings that count, in their currency; it keeps what it had when
    /// none do.
    fn price_from(&self, item_id: i64, market: &EbayMarket, note: Option<&str>) -> Result<()> {
        if let Some(range) = &market.range {
            self.db
                .save_price(item_id, range.median, &range.currency, note)?;
            self.emit_item(item_id);
        }
        Ok(())
    }

    /// Only these listings of the card's last search are the card: the range counts them alone. `note` says who
    /// chose and why (an agent, the local model); the user's own choice has none, and takes theirs away.
    pub fn keep_ebay_listings(
        &self,
        item_id: i64,
        ids: &[String],
        note: &str,
    ) -> Result<EbayMarket> {
        let mut market =
            self.db.item(item_id)?.market.ok_or_else(|| {
                Error::msg("search the card's listings first (find_ebay_listings)")
            })?;
        crate::ebay::browse::keep(&mut market, ids, note).map_err(Error::msg)?;
        self.db.save_market(item_id, &market)?;
        self.emit_item(item_id);
        Ok(market)
    }

    /// Searches eBay for an identified card's active listings, by its fields or `query`, on `marketplace` (an eBay
    /// site id, e.g. EBAY_DE; default: Settings' search site), and keeps them and their price range on the card.
    pub async fn find_ebay_listings(
        &self,
        item_id: i64,
        query: Option<String>,
        auctions: bool,
        limit: Option<u32>,
        marketplace: Option<String>,
    ) -> Result<EbayMarket> {
        let item = self.db.item_summary(item_id)?;
        let site = marketplace
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| self.settings.get().ebay.search_marketplace);
        let mut search = crate::ebay::browse::search_for(&item, crate::ebay::sites::site_of(&site))
            .ok_or_else(|| Error::msg("the card isn't identified yet: identify it first"))?;
        if let Some(q) = query
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty())
        {
            search.query = q;
        }
        search.auctions = auctions;
        if let Some(limit) = limit {
            search.limit = limit.clamp(1, crate::ebay::browse::MAX_LIMIT);
        }
        let client = self.ebay.app.client(&self.settings).await?;
        let (total, listings) = crate::ebay::browse::search(&client, &mut search).await?;
        // The card may have become another one meanwhile (a pick, an edit, a new recognition), which drops its
        // listings: these are of the card it was.
        let now = self.db.item_summary(item_id)?;
        if now.card != item.card || now.id_type != item.id_type {
            return Err(Error::msg(
                "the card changed while eBay was searched: search again",
            ));
        }
        let market = crate::ebay::browse::market(&search, total, listings);
        self.db.save_market(item_id, &market)?;
        self.emit_item(item_id);
        Ok(market)
    }

    /// The cards waiting for an AI agent to do `task`, oldest first: (session id, item id), of one session or of
    /// all.
    pub fn agent_waiting(&self, session_id: Option<&str>, task: AgentTask) -> Vec<(String, i64)> {
        let mut cards: Vec<(String, i64)> = self
            .agent_waits
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, w)| w.task == task && session_id.is_none_or(|s| s == w.session_id))
            .map(|(id, w)| (w.session_id.clone(), *id))
            .collect();
        cards.sort_by_key(|(_, id)| *id);
        cards
    }

    /// How many cards wait for an AI agent, for anything.
    pub fn agent_waiting_count(&self, session_id: Option<&str>) -> usize {
        self.agent_waits
            .lock()
            .unwrap()
            .values()
            .filter(|w| session_id.is_none_or(|s| s == w.session_id))
            .count()
    }

    /// Hands an AI agent's answer to the card waiting for it.
    pub fn answer_agent(&self, item_id: i64, answer: AgentAnswer) -> Result<()> {
        let wait = {
            let mut waits = self.agent_waits.lock().unwrap();
            match waits.get(&item_id) {
                Some(w) if w.task != answer.task() => {
                    return Err(Error::msg(format!(
                        "card {item_id} waits to be {}, not {}",
                        w.task.done(),
                        answer.task().done()
                    )))
                }
                _ => waits.remove(&item_id),
            }
        }
        .ok_or_else(|| {
            Error::msg(match answer.task() {
                AgentTask::Identify => format!("card {item_id} isn't waiting for an AI agent"),
                AgentTask::Price => format!("card {item_id} isn't waiting for an AI agent's price"),
                AgentTask::Grade => format!("card {item_id} isn't waiting for an AI agent's grade"),
                AgentTask::Crop => {
                    format!("card {item_id} isn't waiting for an AI agent's corners")
                }
            })
        })?;
        wait.answer
            .send(answer)
            .map_err(|_| Error::msg(format!("card {item_id} isn't waiting for an AI agent")))
    }

    /// Sends the card to the session's card-grader endpoint; the poller stores the result.
    async fn submit_grading(
        &self,
        session: &Session,
        client: &XimilarClient,
        item: &ItemDetail,
        cancel: &CancellationToken,
    ) -> Result<()> {
        // Grading wants the full scan, not the preview.
        let (front, back) = scans_b64(item).await?;
        let body = grading::build_request(
            session.options.grading_mode(),
            &session.options.condition_mode,
            &front,
            back.as_deref(),
        );
        let job = grading::submit(client, &body, cancel).await?;
        self.db.set_job(item.summary.id, JobKind::Grading, &job)
    }

    /// Sends the card's sides, as scanned, to be cropped; the poller saves the pictures.
    async fn submit_crop(
        &self,
        session: &Session,
        client: &XimilarClient,
        item: &ItemDetail,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let (front, back) = scans_b64(item).await?;
        let body = grading::build_crop_request(&front, back.as_deref(), session.options.crop_level);
        let job = grading::submit(client, &body, cancel).await?;
        self.db.set_job(item.summary.id, JobKind::Crop, &job)
    }

    /// Where a session's cropped pictures go.
    pub fn crop_dir(&self, session: &Session) -> PathBuf {
        match session.options.crop_folder.trim() {
            "" => self.session_dir(&session.id).join("crops"),
            folder => PathBuf::from(folder),
        }
    }

    /// Identifies the card with the on-device model: no API calls, no prices or alternatives.
    async fn identify_locally(
        &self,
        session: &Session,
        item: &ItemDetail,
        more: bool,
    ) -> Result<()> {
        let image = item
            .preview_path
            .clone()
            .unwrap_or_else(|| item.summary.front_path.clone());
        let model = &session.options.local_model;
        // The back, when the session reads both sides (on by default for sports cards, which print the number, year
        // and set there).
        let back = item
            .back_preview_path
            .as_deref()
            .filter(|_| session.options.both_sides)
            .map(Path::new);
        let (rec, mut raw) = self
            .local
            .identify(model, Path::new(&image), back, session.id_mode)
            .await?;
        // Before the card is saved, so it is never seen identified without its title.
        let title = if session.options.writes_titles() && self.local.writes_titles(model) {
            let kind = Kind::of_type(&rec.id_type).unwrap_or(Kind::Tcg);
            let written = self
                .local
                .write_title(model, Path::new(&image), back, &rec.card, kind)
                .await;
            match written {
                Ok(answer) => {
                    let titles = self.titles(&session.id);
                    let exact = session.options.title_chosen();
                    let title =
                        crate::local::title::written(&answer, &rec.card, kind, &titles, exact);
                    raw["title"] = answer;
                    title
                }
                // The card is identified all the same: it keeps its automatic title.
                Err(e) => {
                    tracing::warn!("title of item {}: {e}", item.summary.id);
                    raw["title"] = json!({"error": e.to_string()});
                    String::new()
                }
            }
        } else {
            String::new()
        };
        self.db.save_recognition(
            item.summary.id,
            &rec.id_type,
            &rec.card,
            rec.confidence.as_deref(),
            None,
            None,
            None,
            &raw,
            0,
            identified(more),
        )?;
        if !title.is_empty() {
            self.db.save_title(item.summary.id, &title)?;
        }
        Ok(())
    }

    /// Grades the card with the on-device model (after identifying it, or alone in a grade-only session).
    async fn grade_locally(&self, session: &Session, item: &ItemDetail) -> Result<()> {
        let image = item
            .preview_path
            .clone()
            .unwrap_or_else(|| item.summary.front_path.clone());
        let model = &session.options.local_model;
        let grading = session.options.grading_mode();
        let sides: Vec<PathBuf> = [Some(image), item.back_preview_path.clone()]
            .into_iter()
            .flatten()
            .map(PathBuf::from)
            .collect();
        let scale = crate::local::grade::scale(&session.options.condition_mode);
        let g = self.local.grade(model, &sides, grading, scale).await?;
        // A grade's condition is a label of the scale too, and the same label means another step on another scale
        // ("Light Played" on Cardmarket's and Whatnot's): exports read it on this one.
        let mut raw = g.raw;
        raw["scale"] = json!(scale.id);
        self.db.save_grading(
            item.summary.id,
            g.grade,
            g.condition.as_deref(),
            &raw,
            &[],
            None,
        )
    }

    /// Polls the session's grading and crop jobs until none is left and nothing new can come.
    async fn poll_grading(
        self: Arc<Self>,
        session: Session,
        client: XimilarClient,
        dispatch_done: watch::Receiver<bool>,
        cancel: CancellationToken,
    ) {
        loop {
            let jobs = self.db.jobs(&session.id).unwrap_or_default();
            if jobs.is_empty() && *dispatch_done.borrow() {
                return;
            }
            for (item_id, kind, job) in jobs {
                if cancel.is_cancelled() {
                    return;
                }
                let what = kind.as_str();
                // Why the job is over without a result, if it is: only that part of the card fails.
                let failed = match grading::status(&client, &job, &cancel).await {
                    Ok(JobStatus::Pending) => continue,
                    Ok(JobStatus::Done) => {
                        let stored = match kind {
                            JobKind::Grading => {
                                self.store_grading(&session, &client, item_id, &job, &cancel)
                                    .await
                            }
                            JobKind::Crop => {
                                self.store_crop(&session, &client, item_id, &job, &cancel)
                                    .await
                            }
                            // A price is never a job that is out (`Db::jobs` lists none).
                            JobKind::Price => continue,
                        };
                        stored.err().and_then(|e| {
                            tracing::warn!("{what} result of item {item_id}: {e}");
                            (!matches!(e, Error::Api(ApiError::Cancelled)))
                                .then(|| format!("{what}: {e}"))
                        })
                    }
                    Ok(JobStatus::Failed(why)) => Some(format!("{what} failed: {why}")),
                    Err(ApiError::Cancelled) => return,
                    Err(e) if e.failure() == Failure::Retry => {
                        tracing::warn!("{what} status of item {item_id}: {e}");
                        continue;
                    }
                    // Asking again won't help (the token changed, the job expired): without this the poller would
                    // keep the session running forever.
                    Err(e) => Some(format!("{what}: {e}")),
                };
                if let Some(why) = failed {
                    let _ = self.db.fail_job(item_id, kind, &why);
                }
                self.emit_item(item_id);
                self.emit_session(&session.id);
            }
            tokio::select! {
                _ = tokio::time::sleep(GRADING_POLL) => {},
                _ = cancel.cancelled() => return,
            }
        }
    }

    /// Reads a finished grading job, in the mode it was submitted in (settings may have changed since).
    async fn store_grading(
        &self,
        session: &Session,
        client: &XimilarClient,
        item_id: i64,
        job: &str,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let response = grading::result(client, job, cancel).await?;
        let endpoint = response["endpoint"].as_str();
        let mode = match endpoint {
            Some(e) => GradingMode::parse(e),
            None => session.options.grading_mode(),
        };
        let dir = self.session_dir(&session.id).join("grading");
        let dir = dir.as_path();
        let summary = grading::summarize(mode, &response);
        std::fs::create_dir_all(dir)?;
        let mut images = Vec::new();
        for (record, key, url) in &summary.images {
            let ext = url
                .rsplit('.')
                .next()
                .filter(|e| e.len() <= 4 && !e.contains('/'))
                .unwrap_or("webp");
            let path = dir.join(format!("{item_id}_{record}_{key}.{ext}"));
            match client.download(url).await {
                Ok(bytes) => {
                    std::fs::write(&path, bytes)?;
                    images.push(path.to_string_lossy().into_owned());
                }
                Err(e) => tracing::warn!("grading image {url}: {e}"),
            }
        }
        self.db.save_grading(
            item_id,
            summary.grade,
            summary.condition.as_deref(),
            &json!({"endpoint": mode.as_str(), "response": response}),
            &images,
            summary.error.map(|e| format!("grading: {e}")).as_deref(),
        )
    }

    /// Saves a crop job's pictures (Ximilar's are temporary WebPs).
    async fn store_crop(
        &self,
        session: &Session,
        client: &XimilarClient,
        item_id: i64,
        job: &str,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let response = grading::result(client, job, cancel).await?;
        let item = self.db.item(item_id)?;
        let mut sides = Vec::new();
        for side in grading::crop_sides(&response) {
            let crop = match side.url {
                Ok(url) => Ok(Cropped::Webp(client.download(&url).await?.to_vec())),
                Err(why) => Err(why),
            };
            sides.push((side.side, crop));
        }
        let raw = json!({"endpoint": grading::CROP_ENDPOINT, "response": response});
        self.save_crops(session, &item, sides, &raw).await
    }

    /// Saves a card's crops, whoever cut them, in the session's file type and named after the card's files; a
    /// side without one is the crop's error, beside the sides that have one.
    async fn save_crops(
        &self,
        session: &Session,
        item: &ItemDetail,
        sides: Vec<(String, std::result::Result<Cropped, String>)>,
        raw: &Value,
    ) -> Result<()> {
        let dir = self.crop_dir(session);
        std::fs::create_dir_all(&dir)?;
        let format = session.options.crop_format;
        let mut images = Vec::new();
        let mut errors = Vec::new();
        for (side, crop) in sides {
            let crop = match crop {
                Ok(crop) => crop,
                Err(why) => {
                    errors.push(format!("{side}: {why}"));
                    continue;
                }
            };
            let source = match side.as_str() {
                "back" => item.summary.back_path.as_deref(),
                _ => Some(item.summary.front_path.as_str()),
            };
            let stem = source
                .and_then(|p| Path::new(p).file_stem())
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| format!("card_{}_{}", item.summary.seq, side));
            let path = crop_path(&dir, &stem, format, &item.crop_images, &images);
            let target = path.clone();
            tokio::task::spawn_blocking(move || -> Result<()> {
                std::fs::write(&target, crop.file(format)?)?;
                Ok(())
            })
            .await
            .map_err(|e| Error::msg(e.to_string()))??;
            images.push(path.to_string_lossy().into_owned());
        }
        if images.is_empty() && errors.is_empty() {
            errors.push("the crop job returned no pictures".into());
        }
        let error = (!errors.is_empty()).then(|| format!("crop: {}", errors.join("; ")));
        self.db
            .save_crop(item.summary.id, raw, &images, error.as_deref())
    }
}

/// Takes a card off the list of those waiting for an AI agent when its wait ends.
struct Waiting<'a> {
    waits: &'a Mutex<HashMap<i64, AgentWait>>,
    item_id: i64,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.waits.lock().unwrap().remove(&self.item_id);
    }
}

/// An identified card's status: it waits (`grading`) for the stages that follow, if any do.
fn identified(more: bool) -> ItemStatus {
    if more {
        ItemStatus::Grading
    } else {
        ItemStatus::Done
    }
}

/// Stopped, offline or refused for the token: the same call may pass on a later run.
fn comes_back(e: &Error) -> bool {
    matches!(e, Error::Api(e) if matches!(e, ApiError::Cancelled) || e.failure() != Failure::Reject)
}

/// The card's front, and its back when that is wanted and there is one, as an LLM service is shown them.
async fn llm_pictures(item: &ItemDetail, back: bool, edge: u32) -> Result<Vec<llm::Picture>> {
    let front = item
        .preview_path
        .clone()
        .unwrap_or_else(|| item.summary.front_path.clone());
    let back = item
        .back_preview_path
        .clone()
        .or_else(|| item.summary.back_path.clone())
        .filter(|path| back && !path.is_empty());
    let sides = [("front", Some(front)), ("back", back)];
    tokio::task::spawn_blocking(move || {
        sides
            .into_iter()
            .filter_map(|(side, path)| path.map(|path| (side, path)))
            .map(|(side, path)| {
                let img = imaging::fit_long_edge(&imaging::open(Path::new(&path))?, edge);
                let size = (img.width(), img.height());
                Ok(llm::Picture {
                    label: format!("The card's {side}, {} × {} pixels:", size.0, size.1),
                    jpeg: imaging::jpeg_bytes(&img, 90)?,
                    size,
                })
            })
            .collect()
    })
    .await
    .map_err(|e| Error::msg(e.to_string()))?
}

/// The card's sides as scanned, for the card-grader (grading and cropping want the full scan, not the preview).
async fn scans_b64(item: &ItemDetail) -> Result<(String, Option<String>)> {
    let front = encode(
        PathBuf::from(&item.summary.front_path),
        imaging::GRADING_LONG_EDGE,
    )
    .await?;
    let back = match &item.summary.back_path {
        Some(b) => Some(encode(PathBuf::from(b), imaging::GRADING_LONG_EDGE).await?),
        None => None,
    };
    Ok((front, back))
}

/// The crops are what gets listed and shared: kept close to Ximilar's own quality.
const CROP_QUALITY: u8 = 95;
/// The `endpoint` of a crop record Cardloader cut itself (Ximilar's is `grading::CROP_ENDPOINT`).
pub const CUT_ENDPOINT: &str = "crop";

/// A crop to save: Ximilar's WebP as downloaded, or a picture cut here.
enum Cropped {
    Webp(Vec<u8>),
    Picture(image::DynamicImage),
}

impl Cropped {
    /// The file to save: Ximilar's WebP as it is when that is the type wanted, else encoded.
    fn file(self, format: CropFormat) -> Result<Vec<u8>> {
        let img = match self {
            Cropped::Webp(webp) if format == CropFormat::Webp => return Ok(webp),
            Cropped::Webp(webp) => {
                image::load_from_memory(&webp).map_err(|e| Error::msg(e.to_string()))?
            }
            Cropped::Picture(img) => img,
        };
        encode_crop(&img, format)
    }
}

/// A picture as a crop file. WebP is lossless here (the `image` crate writes no other), so larger than Ximilar's.
fn encode_crop(img: &image::DynamicImage, format: CropFormat) -> Result<Vec<u8>> {
    let lossless = match format {
        CropFormat::Jpeg => return imaging::jpeg_bytes(img, CROP_QUALITY),
        CropFormat::Png => image::ImageFormat::Png,
        CropFormat::Webp => image::ImageFormat::WebP,
    };
    let mut out = Vec::new();
    image::DynamicImage::ImageRgb8(img.to_rgb8())
        .write_to(&mut std::io::Cursor::new(&mut out), lossless)
        .map_err(|e| Error::msg(e.to_string()))?;
    Ok(out)
}

/// One side cut out of its scan.
struct Cut {
    picture: image::DynamicImage,
    corners: Quad,
    /// The scan lies the other way up than the preview the corners were found on.
    turned: bool,
}

/// A side's full scan, and whether it lies the other way up than its preview, which is what is shown and looked
/// at: a scan in the user's folder stays as it was when its card was turned upright.
pub(crate) fn open_scan(
    scan: Option<String>,
    preview: Option<String>,
) -> std::result::Result<(image::DynamicImage, bool), String> {
    let scan = scan
        .filter(|s| !s.is_empty())
        .ok_or("the card has no picture of this side")?;
    let scan = imaging::open(Path::new(&scan)).map_err(|e| format!("cannot read {scan}: {e}"))?;
    let turned = preview
        .and_then(|p| imaging::open(Path::new(&p)).ok())
        .is_some_and(|preview| crop::turned(&scan, &preview));
    Ok((scan, turned))
}

/// Cuts a side out of its scan at the corners found on its preview, turned to the scan where that lies the other
/// way up.
fn cut_side(
    corners: std::result::Result<Quad, String>,
    scan: Option<String>,
    preview: Option<String>,
) -> std::result::Result<Cut, String> {
    let corners = corners?;
    let (scan, turned) = open_scan(scan, preview)?;
    let on_scan = if turned { corners.turned() } else { corners };
    Ok(Cut {
        picture: crop::cut(&scan, &on_scan),
        corners,
        turned,
    })
}

/// `<stem>.<ext>` in the crop folder, unless another file has that name (scans are `scan_0001` in every session):
/// then `<stem>_2.<ext>`, … The card's own earlier crop is written over.
fn crop_path(
    dir: &Path,
    stem: &str,
    format: CropFormat,
    earlier: &[String],
    taken: &[String],
) -> PathBuf {
    let ext = format.extension();
    let mut n = 1;
    loop {
        let name = match n {
            1 => format!("{stem}.{ext}"),
            n => format!("{stem}_{n}.{ext}"),
        };
        let path = dir.join(name);
        let text = path.to_string_lossy();
        if !taken.iter().any(|t| *t == text)
            && (!path.exists() || earlier.iter().any(|e| *e == text))
        {
            return path;
        }
        n += 1;
    }
}

fn derive_images(unit: &Unit, dir: &Path) -> Result<ItemImages> {
    let stem = uuid::Uuid::new_v4().simple().to_string();
    let mut images = ItemImages::default();
    match imaging::make_derivatives(&unit.front, dir, &stem) {
        Ok((thumb, preview)) => {
            images.thumb = Some(thumb);
            images.preview = Some(preview);
        }
        Err(e) => {
            images.error = Some(format!("cannot read {}: {e}", unit.front.display()));
            return Ok(images);
        }
    }
    if let Some(back) = &unit.back {
        match imaging::make_derivatives(back, dir, &format!("{stem}b")) {
            Ok((_, preview)) => images.back_preview = Some(preview),
            Err(e) => images.error = Some(format!("cannot read {}: {e}", back.display())),
        }
    }
    Ok(images)
}

async fn read_b64(path: PathBuf) -> Result<String> {
    let bytes = tokio::fs::read(&path).await?;
    Ok(imaging::b64(&bytes))
}

async fn encode(path: PathBuf, long_edge: u32) -> Result<String> {
    tokio::task::spawn_blocking(move || imaging::encode_for_upload(&path, long_edge, 92))
        .await
        .map_err(|e| Error::msg(e.to_string()))?
}

/// Recognition gets a preview of at most `PREVIEW_LONG_EDGE` px, which 300 dpi nearly fills; only grading and
/// cropping use the full scan, so a session that does neither scans at 300 dpi at most.
const IDENTIFICATION_DPI: u32 = 300;

fn scan_settings(options: &SessionOptions) -> ScanSettings {
    // A crop is as sharp as the scan it is cut from, whoever cuts it.
    let grades = (options.grading_mode() != GradingMode::Off && !options.grades_locally())
        || options.crops();
    ScanSettings {
        dpi: if grades {
            options.scan.dpi
        } else {
            options.scan.dpi.min(IDENTIFICATION_DPI)
        },
        ..options.scan.clone()
    }
}

/// Scanner sessions run with the scanner settings as they are now, so a change in Settings applies to
/// sessions that are continued too. A duplex scan gives front + back of every card.
fn with_scanner(options: &SessionOptions, scan: &ScanSettings) -> SessionOptions {
    SessionOptions {
        scan: scan.clone(),
        pairing: if scan.duplex {
            Pairing::FrontBack
        } else {
            Pairing::Single
        },
        ..options.clone()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::settings::Settings;
    use image::{Rgb, RgbImage};
    use serde_json::Value;
    use std::time::Instant;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, Request, ResponseTemplate};

    #[derive(Default)]
    pub(crate) struct Recorder {
        sessions: Mutex<Vec<Session>>,
        items: Mutex<Vec<ItemSummary>>,
    }

    impl Recorder {
        /// The last update of session `id` the UI got.
        pub(crate) fn last_session(&self, id: &str) -> Option<Session> {
            let sessions = self.sessions.lock().unwrap();
            sessions.iter().rev().find(|s| s.id == id).cloned()
        }
    }

    impl EventSink for Recorder {
        fn session(&self, session: Session) {
            self.sessions.lock().unwrap().push(session);
        }
        fn item(&self, item: ItemSummary) {
            self.items.lock().unwrap().push(item);
        }
    }

    pub(crate) async fn mock_ximilar() -> MockServer {
        let server = MockServer::start().await;
        let ok = |body: Value| ResponseTemplate::new(200).set_body_json(body);
        // Auto mode's /analyze tags and identifies the card in one call.
        for p in ["/collectibles/v2/analyze", "/collectibles/v2/tcg_id"] {
            Mock::given(method("POST"))
            .and(path(p))
            .respond_with(ok(json!({"records": [{"_objects": [{"name": "Card",
                "_tags": {"Category": [{"name": "Card/Trading Card Game"}]}, "_identification": {
                "best_match": {"name": "Charizard ex", "full_name": "Charizard ex OBF 125", "set": "Obsidian Flames",
                    "set_code": "OBF", "card_number": "125", "year": 2023, "subcategory": "Pokemon",
                    "links": {"tcgplayer.com": "https://example.com/1"},
                    "price_stats": [{"stats_type": "ungraded", "value": {"median": 12.5}}]},
                "alternatives": [{"name": "Charizard ex", "full_name": "Charizard ex OBF 223", "set": "Obsidian Flames",
                    "set_code": "OBF", "card_number": "223", "year": 2023,
                    "price_stats": [{"stats_type": "ungraded", "value": {"median": 80.0}}]}],
                "distances": [0.2, 0.34]}},
                {"name": "Slab Label", "_tags": {"Company": [{"name": "PSA"}]},
                 "_identification": {"best_match": {"grade": "10", "certificate_number": "87654321"}}}]}]})))
            .mount(&server)
            .await;
        }
        Mock::given(method("POST"))
            .and(path("/account/v2/request/"))
            .respond_with(ok(json!({"id": "job-1", "status": "CREATED"})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-1/status"))
            .respond_with(ok(json!({"status": "DONE"})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-1"))
            .respond_with(ok(json!({"id": "job-1", "status": "DONE", "response": {"endpoint": "grade", "records": [
                {"grades": {"corners": 8.0, "edges": 8.0, "surface": 6.0, "centering": 9.0, "final": 7.5, "condition": "Near Mint"},
                 "_full_url_card": format!("{}/files/full.webp", server.uri())},
                {"grades": {"final": 7.0}}]}})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/files/full.webp"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"RIFF....WEBP".to_vec()))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/cards-cloud/v2/session/"))
            .respond_with(ok(json!({"id": "remote-1", "status": "live"})))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/cards-cloud/v2/session/remote-1/identifications/"))
            .respond_with(ok(
                json!({"received": 1, "created": 1, "updated": 0, "duplicates": 0}),
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/cards-cloud/v2/session/remote-1/images/"))
            .respond_with(ok(json!({"id": "row-1"})))
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path("/cards-cloud/v2/identification/row-1/"))
            .respond_with(ok(json!({"id": "row-1"})))
            .mount(&server)
            .await;
        for p in ["/cards-cloud/v2/session/remote-1/close/"] {
            Mock::given(method("POST"))
                .and(path(p))
                .respond_with(ok(json!({})))
                .mount(&server)
                .await;
        }
        server
    }

    fn bodies(requests: &[Request], p: &str) -> Vec<Value> {
        requests
            .iter()
            .filter(|r| r.url.path() == p)
            .map(|r| serde_json::from_slice(&r.body).unwrap_or(Value::Null))
            .collect()
    }

    /// A scanner session that is run again scans with the scanner settings as they are in Settings now.
    #[tokio::test(flavor = "multi_thread")]
    async fn scanner_session_uses_current_scan_settings() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let scan = ScanSettings {
            dpi: 300,
            duplex: true,
            rotation: ScanRotation::UpsideDown,
            back_first: true,
            ..ScanSettings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                scan: scan.clone(),
                ..Settings::default()
            },
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Scans".into(),
                source_kind: SourceKind::Scanner,
                source_ref: "fujitsu:fi-8170:1234".into(),
                id_mode: IdMode::Tcg,
                options: SessionOptions {
                    pairing: Pairing::Single,
                    scan: ScanSettings {
                        duplex: false,
                        ..ScanSettings::default()
                    },
                    ..SessionOptions::default()
                },
            })
            .unwrap();

        runner.start(&session.id).unwrap();
        let options = db.session(&session.id).unwrap().options;
        assert_eq!(options.scan, scan);
        assert_eq!(options.pairing, Pairing::FrontBack);
        runner.stop(&session.id).ok();
    }

    #[test]
    fn scans_at_300_dpi_without_grading() {
        let mut options = SessionOptions {
            scan: ScanSettings {
                dpi: 600,
                ..ScanSettings::default()
            },
            ..SessionOptions::default()
        };
        assert_eq!(scan_settings(&options).dpi, 300);
        options.grading = GradingMode::Grade;
        assert_eq!(scan_settings(&options).dpi, 600);
        options.engine = Engine::Local;
        assert_eq!(scan_settings(&options).dpi, 300);
        // A crop is cut from the scan, whoever cuts it: it wants the sharpest one.
        options.task = Task::Crop;
        options.grading = GradingMode::Off;
        assert_eq!(scan_settings(&options).dpi, 600);
    }

    /// A folder of two front/back cards, auto-detected, graded and synced — end to end against a mock API.
    #[tokio::test(flavor = "multi_thread")]
    async fn retry_reads_a_picture_again() {
        let server = mock_ximilar().await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        let card = RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]));
        card.save(cards.join("a.png")).unwrap();
        // Half a file, as a scanner's software leaves it while it still writes.
        std::fs::write(cards.join("b.png"), b"not a picture yet").unwrap();
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: server.uri(),
                ..Settings::default()
            },
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Retry".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        let finished = |runner: &Arc<Runner>| {
            let (db, runner, id) = (db.clone(), runner.clone(), session.id.clone());
            async move {
                let started = Instant::now();
                loop {
                    let s = db.session(&id).unwrap();
                    if !runner.is_running(&id) && s.status != SessionStatus::Running {
                        return s;
                    }
                    assert!(started.elapsed() < Duration::from_secs(30), "{s:?}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        };
        runner.start(&session.id).unwrap();
        assert_eq!(finished(&runner).await.counts.errors, 1);
        let broken = db
            .items(&session.id)
            .unwrap()
            .into_iter()
            .find(|i| i.status == ItemStatus::Error)
            .unwrap();
        assert!(broken.error.as_deref().unwrap().starts_with("cannot read"));

        // Still broken: the same error, not a missing preview.
        db.requeue(&session.id, Some(&[broken.id])).unwrap();
        runner.analyse_queued(&session.id).unwrap();
        finished(&runner).await;
        let again = db.item(broken.id).unwrap();
        assert!(
            again
                .summary
                .error
                .as_deref()
                .unwrap()
                .starts_with("cannot read"),
            "{:?}",
            again.summary.error
        );

        card.save(cards.join("b.png")).unwrap();
        db.requeue(&session.id, Some(&[broken.id])).unwrap();
        runner.analyse_queued(&session.id).unwrap();
        let s = finished(&runner).await;
        assert_eq!((s.counts.done, s.counts.errors), (2, 0), "{s:?}");
        let fixed = db.item(broken.id).unwrap();
        assert!(fixed.preview_path.is_some() && fixed.summary.thumb_path.is_some());
        assert_eq!(fixed.summary.card.name, "Charizard ex");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn folder_session_end_to_end() {
        let server = mock_ximilar().await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for name in ["a_front", "a_back", "b_front", "b_back"] {
            RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
                .save(cards.join(format!("{name}.png")))
                .unwrap();
        }

        let db = Db::memory().unwrap();
        let settings = Settings {
            api_base_url: server.uri(),
            concurrency: 2,
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            settings,
            "token",
        ));
        let events = Arc::new(Recorder::default());
        let runner = Runner::new(
            None,
            events.clone(),
            db.clone(),
            store,
            dir.path().join("data"),
        );

        let session = db
            .create_session(&NewSession {
                name: "E2E".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: SessionOptions {
                    grading: GradingMode::Grade,
                    pairing: Pairing::FrontBack,
                    sync_remote: true,
                    location_id: db
                        .create_group(GroupKind::Location, "Box 3, Row B", "")
                        .ok()
                        .map(|g| g.id),
                    collection_id: db
                        .create_group(GroupKind::Collection, "For sale", "")
                        .ok()
                        .map(|g| g.id),
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();

        let started = Instant::now();
        let session = loop {
            let s = db.session(&session.id).unwrap();
            if !runner.is_running(&s.id) && s.status != SessionStatus::Running {
                break s;
            }
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "session did not finish: {s:?}"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        };

        assert_eq!(session.status, SessionStatus::Completed, "{session:?}");
        assert_eq!(session.counts.total, 2);
        assert_eq!(session.counts.done, 2);
        assert_eq!(session.counts.synced, 2);
        assert_eq!(session.remote_session_id.as_deref(), Some("remote-1"));
        assert_eq!(session.counts.total_price, 25.0);

        let items = db.items(&session.id).unwrap();
        for item in &items {
            assert_eq!(item.card.name, "Charizard ex");
            assert_eq!(item.id_type.as_deref(), Some("tcg"));
            assert_eq!(item.confidence.as_deref(), Some("high"));
            assert_eq!(item.grade, Some(7.5));
            assert_eq!(
                (&*item.location, &*item.collection),
                ("Box 3, Row B", "For sale"),
                "the session's box and collection"
            );
            assert_eq!(item.condition.as_deref(), Some("Near Mint"));
            let slab = item.slab.as_ref().unwrap();
            assert_eq!(
                (&*slab.company, &*slab.grade, &*slab.certificate),
                ("PSA", "10", "87654321")
            );
            assert!(item.back_path.as_deref().unwrap().ends_with("_back.png"));
            let detail = db.item(item.id).unwrap();
            assert_eq!(detail.calls, 2, "analyze + grade");
            let recognition = detail.recognition.unwrap();
            assert_eq!(recognition["endpoint"], "collectibles/v2/analyze");
            assert_eq!(recognition["id_type"], "tcg");
            assert_eq!(detail.grading_images.len(), 1);
            assert!(Path::new(&detail.grading_images[0]).is_file());
            assert!(Path::new(detail.back_preview_path.as_deref().unwrap()).is_file());
        }

        let requests = server.received_requests().await.unwrap();
        assert!(
            bodies(&requests, "/collectibles/v2/tcg_id").is_empty(),
            "one call identifies"
        );
        let analyzed = bodies(&requests, "/collectibles/v2/analyze");
        assert_eq!(analyzed.len(), 2);
        assert_eq!(analyzed[0]["price_stats"], true);
        let grading = bodies(&requests, "/account/v2/request/");
        assert_eq!(grading.len(), 2);
        assert_eq!(
            grading[0]["records"].as_array().unwrap().len(),
            2,
            "front and back are graded together"
        );
        let uploads = bodies(
            &requests,
            "/cards-cloud/v2/session/remote-1/identifications/",
        );
        let rows: Vec<&Value> = uploads
            .iter()
            .flat_map(|b| b["identifications"].as_array().unwrap())
            .collect();
        assert!(
            rows.iter().any(|r| r["grading"]["grades"]["final"] == 7.5),
            "graded rows are re-sent"
        );
        assert!(rows
            .iter()
            .all(|r| r["name"] == "Charizard ex" && r["price_stats"].is_array()));
        assert_eq!(
            bodies(&requests, "/cards-cloud/v2/session/remote-1/images/").len(),
            2
        );
        assert_eq!(
            bodies(&requests, "/cards-cloud/v2/session/remote-1/close/").len(),
            1
        );
        let created = bodies(&requests, "/cards-cloud/v2/session/");
        assert_eq!(created[0]["client"]["name"], "cardloader");

        assert!(
            events.items.lock().unwrap().len() >= 6,
            "items are announced as they change"
        );
        assert!(events
            .sessions
            .lock()
            .unwrap()
            .iter()
            .any(|s| s.status == SessionStatus::Completed));

        // The user picks the other candidate: the card follows it and Cards Cloud gets a PATCH.
        let first = items[0].id;
        let picked = runner.pick_match(first, 0, &Reviewer::User).unwrap();
        assert_eq!(picked.summary.card.card_number, "223");
        assert_eq!(picked.summary.price, Some(80.0));
        assert_eq!(picked.summary.confidence.as_deref(), Some("medium"));
        assert!(picked.summary.picked && !picked.summary.synced);
        assert_eq!(picked.summary.grade, Some(7.5), "grading stays");
        assert_eq!(picked.summary.slab, items[0].slab, "so does the slab label");
        let started = Instant::now();
        while !db.item_summary(first).unwrap().synced {
            assert!(started.elapsed() < Duration::from_secs(10), "pick not sent");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let requests = server.received_requests().await.unwrap();
        let patches = bodies(&requests, "/cards-cloud/v2/identification/row-1/");
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0]["card_number"], "223");
        assert_eq!(patches[0]["price"], 80.0);
        assert_eq!(db.session(&session.id).unwrap().counts.total_price, 92.5);
        // Picking the original back restores it.
        let back = runner.pick_match(first, 0, &Reviewer::User).unwrap();
        assert_eq!(back.summary.card.card_number, "125");
        assert!(back.summary.reviewed, "a pick is a review");
        assert!(runner.pick_match(first, 7, &Reviewer::User).is_err());
        let wait_synced = || async {
            let started = Instant::now();
            while !db.item_summary(first).unwrap().synced {
                assert!(started.elapsed() < Duration::from_secs(10), "edit not sent");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        wait_synced().await;

        // A typed correction travels as a PATCH too; notes and the location stay local.
        let card = back.summary.card.clone();
        let edit = ItemEdit {
            card: CardFields {
                name: " Charizard ".into(),
                card_number: "4".into(),
                ..card.clone()
            },
            price: Some(300.0),
            notes: " crease ".into(),
            location: "Box 1".into(),
            title: String::new(),
        };
        let edited = runner
            .edit_item(first, edit.clone(), &Reviewer::User)
            .unwrap()
            .summary;
        assert!(edited.edited && edited.reviewed && !edited.synced);
        assert_eq!(edited.card.name, "Charizard");
        assert_eq!(
            edited.card.full_name,
            format!("Charizard {} #4", card.set_name),
            "the full name follows"
        );
        assert_eq!((&*edited.notes, &*edited.location), ("crease", "Box 1"));
        wait_synced().await;
        let requests = server.received_requests().await.unwrap();
        let patches = bodies(&requests, "/cards-cloud/v2/identification/row-1/");
        assert_eq!(patches.len(), 3);
        assert_eq!(
            (&patches[2]["name"], &patches[2]["price"]),
            (&json!("Charizard"), &json!(300.0))
        );
        let notes_only = ItemEdit {
            card: edited.card.clone(),
            notes: "no crease".into(),
            ..edit
        };
        runner
            .edit_item(first, notes_only, &Reviewer::User)
            .unwrap();
        assert!(db.item_summary(first).unwrap().synced, "nothing to send");

        // A deleted card takes its thumbnails along and stays deleted when the folder runs again.
        let second = db.item(items[1].id).unwrap();
        assert_eq!(
            runner
                .delete_items(&session.id, &[second.summary.id])
                .unwrap(),
            1
        );
        assert!(!Path::new(second.summary.thumb_path.as_deref().unwrap()).exists());
        assert!(
            Path::new(&second.summary.front_path).exists(),
            "never the user's images"
        );
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "rerun did not finish"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert_eq!(db.session(&session.id).unwrap().counts.total, 1);

        // Analysing a card again doesn't read the source: a new file stays out (for a scanner: no new scan).
        RgbImage::from_pixel(630, 880, Rgb([1, 2, 3]))
            .save(cards.join("c_front.png"))
            .unwrap();
        let calls = db.item(first).unwrap().calls;
        assert_eq!(db.requeue(&session.id, Some(&[first])).unwrap(), 1);
        runner.analyse_queued(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "rerun did not finish"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let s = db.session(&session.id).unwrap();
        assert_eq!((s.counts.total, s.counts.done), (1, 1), "{s:?}");
        assert!(db.item(first).unwrap().calls > calls, "analysed again");
    }

    /// A session continued from Cards Cloud: the files whose cards are there already are skipped, the rest
    /// are added to the (reopened) remote session under keys made from their names.
    #[tokio::test(flavor = "multi_thread")]
    async fn continuing_a_cards_cloud_session() {
        let server = mock_ximilar().await;
        let ok = |body: Value| ResponseTemplate::new(200).set_body_json(body);
        Mock::given(method("GET"))
            .and(path("/cards-cloud/v2/session/remote-1/"))
            .respond_with(ok(json!({"id": "remote-1", "status": "closed"})))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/cards-cloud/v2/session/remote-1/reopen/"))
            .respond_with(ok(json!({"id": "remote-1", "status": "live"})))
            .mount(&server)
            .await;
        let done_elsewhere = source::file_key(Path::new("a.png"));
        Mock::given(method("GET"))
            .and(path("/cards-cloud/v2/identification/"))
            .respond_with(ok(json!({"count": 2, "next": null, "previous": null, "results": [
                {"id": "row-0", "event_id": done_elsewhere}, {"id": "row-9", "event_id": "from-a-stream"}]})))
            .mount(&server)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for name in ["a", "b", "c"] {
            RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
                .save(cards.join(format!("{name}.png")))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let settings = Settings {
            api_base_url: server.uri(),
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            settings,
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Continued".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions {
                    sync_remote: true,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        db.set_remote(&session.id, Some("remote-1"), None).unwrap();
        runner.start(&session.id).unwrap();

        let started = Instant::now();
        let session = loop {
            let s = db.session(&session.id).unwrap();
            if !runner.is_running(&s.id) && s.status != SessionStatus::Running {
                break s;
            }
            assert!(started.elapsed() < Duration::from_secs(30), "{s:?}");
            tokio::time::sleep(Duration::from_millis(100)).await;
        };
        assert_eq!(session.status, SessionStatus::Completed, "{session:?}");
        assert_eq!(session.counts.total, 2, "a.png is in Cards Cloud already");
        let fronts: Vec<String> = db
            .items(&session.id)
            .unwrap()
            .iter()
            .map(|i| i.front_path.clone())
            .collect();
        assert!(
            fronts[0].ends_with("b.png") && fronts[1].ends_with("c.png"),
            "{fronts:?}"
        );

        let requests = server.received_requests().await.unwrap();
        assert!(
            bodies(&requests, "/cards-cloud/v2/session/").is_empty(),
            "no new remote session"
        );
        assert_eq!(
            bodies(&requests, "/cards-cloud/v2/session/remote-1/reopen/").len(),
            1
        );
        let mut keys: Vec<String> = bodies(
            &requests,
            "/cards-cloud/v2/session/remote-1/identifications/",
        )
        .iter()
        .flat_map(|b| b["identifications"].as_array().unwrap().clone())
        .map(|r| r["event_id"].as_str().unwrap().to_string())
        .collect();
        keys.sort();
        keys.dedup();
        let mut expected = vec![
            source::file_key(Path::new("b.png")),
            source::file_key(Path::new("c.png")),
        ];
        expected.sort();
        assert_eq!(keys, expected);
    }

    /// Sports cards named `_F`/`_B`, sent front and back together with `magic_ai` to a custom endpoint.
    #[tokio::test(flavor = "multi_thread")]
    async fn both_sides_to_a_custom_endpoint() {
        let server = MockServer::start().await;
        let side = |name: &str, d: f64| {
            json!({"_objects": [{"name": "Card", "_identification": {"best_match": {"name": name,
                "full_name": format!("1986 Fleer {name} #57"), "year": 1986, "card_number": "57",
                "company": "Fleer", "team": "Chicago Bulls", "serial_number": "43/75"},
                "distances": [d]}}]})
        };
        Mock::given(method("POST"))
            .and(path("/collectibles/v2/acme_sport_id"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "records": [side("Michael Jordan", 0.0), side("Michael Jordan", 0.0)],
                "magic_ai_used": true})))
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for name in ["mj_F.jpg", "mj_B.jpg", "rookie-f.png", "rookie-b.png"] {
            let back = name.contains("_B") || name.contains("-b");
            RgbImage::from_pixel(630, 880, Rgb([30, if back { 20 } else { 120 }, 30]))
                .save(cards.join(name))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: server.uri(),
                ..Settings::default()
            },
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Sports".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Sport,
                options: SessionOptions {
                    pairing: Pairing::FrontBack,
                    both_sides: true,
                    magic_ai: true,
                    custom_endpoint: "/collectibles/v2/acme_sport_id".into(),
                    skip_detection: true,
                    known_category: true,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "run did not finish"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        let items = db.items(&session.id).unwrap();
        assert_eq!(items.len(), 2, "two cards, not four images");
        for item in &items {
            assert_eq!(item.status, ItemStatus::Done, "{item:?}");
            assert_eq!(item.card.name, "Michael Jordan");
            assert_eq!(item.id_type.as_deref(), Some("sport"));
            let c = &item.card;
            assert_eq!(
                [
                    c.brand.as_str(),
                    c.team.as_str(),
                    c.serial.as_str(),
                    c.features.as_str()
                ],
                ["Fleer", "Chicago Bulls", "43/75", ""]
            );
            let detail = db.item(item.id).unwrap();
            assert_eq!(detail.calls, 2, "the request + magic_ai");
            let raw = detail.recognition.unwrap();
            assert_eq!(raw["endpoint"], "collectibles/v2/acme_sport_id");
            assert_eq!(raw["sides"], json!(["front", "back"]));
        }
        let requests = server.received_requests().await.unwrap();
        let sent = bodies(&requests, "/collectibles/v2/acme_sport_id");
        assert_eq!(sent.len(), 2);
        for body in sent {
            assert_eq!(body["magic_ai"], true);
            let records = body["records"].as_array().unwrap();
            assert_eq!(records.len(), 2);
            assert_eq!(records[0]["_id"], "front");
            assert_eq!(records[1]["_id"], "back");
            assert_ne!(records[0]["_base64"], records[1]["_base64"]);
            for r in records {
                assert_eq!(
                    r["_objects"],
                    json!([{"name": "Card", "prob": 1.0, "bound_box": [0, 0, 630, 880],
                        "Top Category": "Card", "Category": "Card/Sport Card"}]),
                    "each side is one card over the whole image, of the session's type"
                );
            }
        }
    }

    /// A CSV with one identified card and one image to analyse: the card is imported as is, the image is
    /// analysed by the run, and an export of the session imports back to the same cards.
    #[tokio::test(flavor = "multi_thread")]
    async fn csv_import_end_to_end() {
        let server = mock_ximilar().await;
        let dir = tempfile::tempdir().unwrap();
        for name in ["known", "new"] {
            RgbImage::from_pixel(630, 880, Rgb([10, 90, 200]))
                .save(dir.path().join(format!("{name}.png")))
                .unwrap();
        }
        let csv = dir.path().join("inventory.csv");
        std::fs::write(
            &csv,
            "Image;Card Name;Set;No.;Price;Notes\nknown.png;Black Lotus;Alpha;232;18500,5;crease\nnew.png;;;;;\n",
        )
        .unwrap();

        let db = Db::memory().unwrap();
        let settings = Settings {
            api_base_url: server.uri(),
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            settings,
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Import".into(),
                source_kind: SourceKind::Csv,
                source_ref: csv.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions {
                    location_id: db
                        .create_group(GroupKind::Location, "Shelf 2", "")
                        .ok()
                        .map(|g| g.id),
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        let rows = source::csv_file::read(&csv).unwrap().rows;
        assert_eq!(
            runner.import_rows(&session.id, rows, false).await.unwrap(),
            1
        );
        let imported = db.items(&session.id).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(
            (&*imported[0].notes, &*imported[0].location),
            ("crease", "Shelf 2"),
            "a row with notes and no location is kept where the session's cards are"
        );
        assert_eq!(imported[0].status, ItemStatus::Done);
        assert_eq!(imported[0].price, Some(18500.5));
        assert!(
            imported[0].thumb_path.is_some(),
            "thumbnail of the imported card"
        );

        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "run did not finish"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let items = db.items(&session.id).unwrap();
        assert_eq!(
            items.len(),
            2,
            "the image-only row was analysed, the known one not again"
        );
        assert_eq!(items[0].card.name, "Black Lotus");
        assert_eq!(items[1].card.name, "Charizard ex");
        assert_eq!(
            db.session(&session.id).unwrap().status,
            SessionStatus::Completed
        );

        // Round trip: export, then import into a new session.
        let exported = dir.path().join("export.csv");
        crate::export::write_csv(&items, &exported, &[], &Default::default()).unwrap();
        let again = source::csv_file::read(&exported).unwrap().rows;
        assert_eq!(again.len(), 2);
        assert!(again.iter().all(|r| r.has_card()));
        assert_eq!(again[1].card.full_name, "Charizard ex OBF 125");
        assert_eq!(again[1].price, Some(12.5));
    }

    /// A session identified by the on-device model: no token, no API calls; the answer becomes the card.
    /// A local session that reads both sides: Qwen gets front and back in one question; LFM asks about the front,
    /// then about the back of a sports card or the bottom strip of a trading card.
    #[tokio::test(flavor = "multi_thread")]
    async fn local_session_reads_the_back_of_sports_cards() {
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 40, 40]))
            .save(cards.join("reaves_front.png"))
            .unwrap();
        RgbImage::from_pixel(630, 880, Rgb([240, 240, 240]))
            .save(cards.join("reaves_back.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                ..Settings::default()
            },
            "",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let reaves = r#"{"name": "Austin Reaves", "card_number": "No. 76", "set_name": "2023 Panini Prizm Basketball",
            "set_code": "", "year": "2023", "game": "basketball"}"#;
        let pikachu = r#"{"name": "Pikachu", "card_number": "No. 76", "set_name": "Base Set", "set_code": "",
            "year": "1999", "game": "pokemon"}"#;
        // Sports sessions read both sides with every model; a small model reads a trading card's number off its
        // front even then, and without the flag no model is shown the back.
        for (model, kind, both_sides, answer, images) in [
            ("qwen3.5-4b", IdMode::Sport, true, reaves, "front+back"),
            ("lfm2.5-vl-3b", IdMode::Sport, true, reaves, "front+back"),
            ("lfm2.5-vl-450m", IdMode::Tcg, true, pikachu, "front+strip"),
            ("qwen3.5-9b", IdMode::Sport, false, reaves, "front"),
        ] {
            crate::local::testing::install_fake(&runner.local, answer);
            let new = NewSession {
                name: model.into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: kind,
                options: SessionOptions {
                    engine: Engine::Local,
                    local_model: model.into(),
                    pairing: Pairing::FrontBack,
                    both_sides,
                    ..SessionOptions::default()
                },
            };
            let session = db.create_session(&new).unwrap();
            runner.start(&session.id).unwrap();
            let started = Instant::now();
            while runner.is_running(&session.id) {
                assert!(
                    started.elapsed() < Duration::from_secs(20),
                    "run did not finish"
                );
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            let items = db.items(&session.id).unwrap();
            assert_eq!(items.len(), 1, "front and back are one card");
            let item = db.item(items[0].id).unwrap();
            assert_eq!(item.summary.status, ItemStatus::Done, "{model}");
            let raw = item.recognition.unwrap();
            assert_eq!(raw["images"], images, "{model}");
            assert_eq!(item.summary.card.card_number, "76");
            if crate::local::catalog::find(model)
                .unwrap()
                .profile
                .whole_card
            {
                assert_eq!(item.summary.card.set_name, "2023 Panini Prizm Basketball");
            } else {
                // A model that takes two looks (LFM) isn't asked for a set name.
                assert_eq!(item.summary.card.set_name, "");
            }
        }
    }

    /// A local session that writes titles asks the model once more per card: a title that names the card and fits is
    /// the card's own, with what it left out added; an answer that is no title leaves the card identified, with its
    /// automatic title.
    #[tokio::test(flavor = "multi_thread")]
    async fn local_session_writes_listing_titles() {
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 40, 40]))
            .save(cards.join("reaves.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                ..Settings::default()
            },
            "",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let read = r#"{"name": "Austin Reaves", "card_number": "76", "set_name": "Prizm", "set_code": "", "year": "2023", "game": "basketball"}"#;
        let titled = r#"{"serial": "12/75", "title": "2023 Panini Prizm Austin Reaves Silver"}"#;
        let qwen = "qwen3.5-4b";
        for (model, write_titles, answer, title) in [
            (
                qwen,
                true,
                titled,
                "2023 Panini Prizm Austin Reaves Silver #76 12/75",
            ),
            (qwen, true, "no idea", ""),
            (qwen, false, titled, ""),
            // Small models aren't asked: what they write isn't on the card.
            ("lfm2.5-vl-3b", true, titled, ""),
        ] {
            // A model in memory isn't loaded again: let go of it, so the next answer is the new fake's.
            runner.local.delete(model).await.unwrap();
            crate::local::testing::install_titling(&runner.local, read, answer);
            let session = db
                .create_session(&NewSession {
                    name: "Titles".into(),
                    source_kind: SourceKind::Folder,
                    source_ref: cards.to_string_lossy().into_owned(),
                    id_mode: IdMode::Sport,
                    options: SessionOptions {
                        engine: Engine::Local,
                        local_model: model.into(),
                        write_titles,
                        ..SessionOptions::default()
                    },
                })
                .unwrap();
            runner.start(&session.id).unwrap();
            let started = Instant::now();
            while runner.is_running(&session.id) {
                assert!(
                    started.elapsed() < Duration::from_secs(20),
                    "run did not finish"
                );
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            let items = db.items(&session.id).unwrap();
            let item = db.item(items[0].id).unwrap();
            assert_eq!(item.summary.status, ItemStatus::Done);
            assert_eq!(item.summary.title, title, "{answer}");
            // What the model said of it is kept with the recognition.
            let said = &item.recognition.unwrap()["title"];
            assert_eq!(said.is_null(), !write_titles || model != qwen, "{said}");
        }
    }

    /// A session of comics goes to comics_id (one record with its language, the front only even when the session
    /// has backs), and the comic's series, issue and publisher become the card's name, number and set.
    #[tokio::test(flavor = "multi_thread")]
    async fn comics_session_end_to_end() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/collectibles/v2/comics_id"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"records": [{"_objects": [
                {"name": "Comics", "Top Category": [{"name": "Comics", "prob": 1.0}], "_identification": {
                    "best_match": {"name": "Planet Comics", "title": "The Lost World", "number": "34",
                        "date": "January 1945", "publisher": "Fiction House",
                        "links": {"ebay.com": "https://example.com/planet-34"},
                        "price_stats": [{"stats_type": "ungraded", "value": {"median": 310.0}}]},
                    "alternatives": [], "distances": [0.21]}}]}]})))
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let comics = dir.path().join("comics");
        std::fs::create_dir_all(&comics).unwrap();
        for name in ["planet-f.png", "planet-b.png"] {
            RgbImage::from_pixel(660, 1000, Rgb([90, 140, 40]))
                .save(comics.join(name))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: server.uri(),
                ..Settings::default()
            },
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Comics".into(),
                source_kind: SourceKind::Folder,
                source_ref: comics.to_string_lossy().into_owned(),
                id_mode: IdMode::Comics,
                options: SessionOptions {
                    pairing: Pairing::FrontBack,
                    both_sides: true,
                    slab: true,
                    known_category: true,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "run did not finish"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        let items = db.items(&session.id).unwrap();
        assert_eq!(items.len(), 1, "front and back are one comic");
        let item = db.item(items[0].id).unwrap();
        assert_eq!(item.summary.status, ItemStatus::Done, "{item:?}");
        assert_eq!(item.summary.id_type.as_deref(), Some("comics"));
        let card = &item.summary.card;
        assert_eq!(
            (
                card.name.as_str(),
                card.card_number.as_str(),
                card.set_name.as_str(),
                card.year.as_str(),
                card.subcategory.as_str(),
                card.full_name.as_str()
            ),
            (
                "Planet Comics",
                "34",
                "Fiction House",
                "January 1945",
                "Comics",
                "Planet Comics #34 The Lost World"
            )
        );
        assert_eq!(item.summary.confidence.as_deref(), Some("high"));
        assert_eq!(item.summary.price, Some(310.0));
        assert_eq!(item.calls, 1);
        assert_eq!(
            item.recognition.unwrap()["endpoint"],
            "collectibles/v2/comics_id"
        );

        let requests = server.received_requests().await.unwrap();
        assert!(
            requests
                .iter()
                .all(|r| r.url.path() == "/collectibles/v2/comics_id"),
            "nothing but comics_id is called"
        );
        let sent = bodies(&requests, "/collectibles/v2/comics_id");
        assert_eq!(sent.len(), 1);
        let body = &sent[0];
        assert_eq!(body["price_stats"], true);
        assert_eq!(body["slab_id"], true);
        assert!(
            body.get("slab_grade").is_none(),
            "comics_id has no slab_grade"
        );
        let records = body["records"].as_array().unwrap();
        assert_eq!(records.len(), 1, "a comic's back is never sent");
        assert_eq!(records[0]["_id"], "front");
        assert_eq!(records[0]["lang"], "en");
        assert_eq!(records[0]["Top Category"], "Comics");
    }

    /// A local session of comics asks about a cover: models that read small print get one question, small ones a
    /// second about the top of the cover, and neither is shown the back.
    #[tokio::test(flavor = "multi_thread")]
    async fn local_session_reads_comics_covers() {
        let dir = tempfile::tempdir().unwrap();
        let comics = dir.path().join("comics");
        std::fs::create_dir_all(&comics).unwrap();
        for name in ["planet_front.png", "planet_back.png"] {
            RgbImage::from_pixel(660, 1000, Rgb([90, 140, 40]))
                .save(comics.join(name))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                ..Settings::default()
            },
            "",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        // The fake gives every question the same answer; each question reads its own fields from it.
        crate::local::testing::install_fake(
            &runner.local,
            r#"{"title": "Planet Comics", "issue": "No. 34", "publisher": "Fiction House", "year": "1945"}"#,
        );
        for (model, images) in [("qwen3.5-4b", "front"), ("lfm2.5-vl-450m", "front+top")] {
            let session = db
                .create_session(&NewSession {
                    name: model.into(),
                    source_kind: SourceKind::Folder,
                    source_ref: comics.to_string_lossy().into_owned(),
                    id_mode: IdMode::Comics,
                    options: SessionOptions {
                        engine: Engine::Local,
                        local_model: model.into(),
                        pairing: Pairing::FrontBack,
                        both_sides: true,
                        ..SessionOptions::default()
                    },
                })
                .unwrap();
            runner.start(&session.id).unwrap();
            let started = Instant::now();
            while runner.is_running(&session.id) {
                assert!(
                    started.elapsed() < Duration::from_secs(20),
                    "run did not finish"
                );
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            let items = db.items(&session.id).unwrap();
            assert_eq!(items.len(), 1, "front and back are one comic");
            let item = db.item(items[0].id).unwrap();
            assert_eq!(item.summary.status, ItemStatus::Done, "{model}");
            assert_eq!(item.summary.id_type.as_deref(), Some("comics"), "{model}");
            assert_eq!(item.summary.confidence.as_deref(), Some("local"));
            let card = &item.summary.card;
            assert_eq!(card.full_name, "Planet Comics #34", "{model}");
            assert_eq!(
                (
                    card.name.as_str(),
                    card.card_number.as_str(),
                    card.set_name.as_str(),
                    card.year.as_str(),
                    card.subcategory.as_str()
                ),
                ("Planet Comics", "34", "Fiction House", "1945", "Comics"),
                "{model}"
            );
            let raw = item.recognition.unwrap();
            assert_eq!(raw["images"], images, "{model}");
            assert_eq!(
                raw["answers"].as_array().unwrap().len(),
                images.split('+').count(),
                "{model}"
            );
            assert_eq!(item.calls, 0);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn local_model_session_without_a_token() {
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([240, 200, 20]))
            .save(cards.join("pikachu.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        // No API base, no token: any call to Ximilar would fail.
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                ..Settings::default()
            },
            "",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let new = NewSession {
            name: "Offline".into(),
            source_kind: SourceKind::Folder,
            source_ref: cards.to_string_lossy().into_owned(),
            id_mode: IdMode::Auto,
            options: SessionOptions {
                engine: Engine::Local,
                grading: GradingMode::Grade,
                ..SessionOptions::default()
            },
        };
        let session = db.create_session(&new).unwrap();
        let err = runner.start(&session.id).unwrap_err();
        assert!(err.to_string().contains("isn't downloaded"), "{err}");

        crate::local::testing::install_fake(
            &runner.local,
            r#"{"name": "Pikachu", "year": "1999", "game": "pokemon", "card_number": "58/102", "set_code": "",
                "corners": 9, "edges": 8.5, "surface": 7, "centering": 9}"#,
        );
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "run did not finish"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        let item = db.item(db.items(&session.id).unwrap()[0].id).unwrap();
        assert_eq!(item.summary.status, ItemStatus::Done);
        // Graded by the local model: mean 8.375, capped at the surface's 7 + 1.
        assert_eq!(item.summary.grade, Some(8.0));
        // On the default scale, eBay's for trading cards.
        assert_eq!(
            item.summary.condition.as_deref(),
            Some("Near Mint or Better")
        );
        let grading = item.grading.clone().unwrap();
        // Whatever the default model is (a fork may choose another).
        let engine = format!("local/{}", crate::local::catalog::DEFAULT_MODEL);
        assert_eq!(grading["engine"], engine.as_str());
        assert_eq!(
            grading["scale"], "ebay_tcg",
            "exports read the condition on it"
        );
        assert_eq!(grading["response"]["records"][0]["grades"]["surface"], 7.0);
        assert_eq!(item.summary.card.full_name, "Pikachu #58/102");
        assert_eq!(item.summary.confidence.as_deref(), Some("local"));
        assert_eq!(item.summary.price, None);
        assert_eq!(item.calls, 0);
        assert_eq!(item.recognition.unwrap()["endpoint"], engine.as_str());

        // Syncing still needs Ximilar.
        db.update_session_meta(
            &s.id,
            &s.name,
            s.id_mode,
            &SessionOptions {
                sync_remote: true,
                ..s.options.clone()
            },
        )
        .unwrap();
        assert!(runner.start(&s.id).is_err(), "no token to sync with");
    }

    /// A rejected token stops the whole session instead of failing every card.
    #[tokio::test(flavor = "multi_thread")]
    async fn bad_token_fails_the_session() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(401).set_body_json(json!({"detail": "Invalid token."})),
            )
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        RgbImage::from_pixel(100, 140, Rgb([1, 2, 3]))
            .save(dir.path().join("x.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let settings = Settings {
            api_base_url: server.uri(),
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("s.json"),
            settings,
            "bad",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "T".into(),
                source_kind: SourceKind::Folder,
                source_ref: dir.path().to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(started.elapsed() < Duration::from_secs(20));
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Failed);
        assert!(s.error.unwrap().contains("Invalid token"));
        assert_eq!(s.counts.queued, 1, "the card stays queued for the next run");
    }

    /// An upside-down card is turned upright: new previews, its scan turned, the badge gone. A file of the
    /// user's own folder would be left alone (the scan here is cardloader's).
    #[test]
    fn turning_a_card_upright() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("s.json"),
            Settings::default(),
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "T".into(),
                source_kind: SourceKind::Scanner,
                source_ref: "fujitsu:fi-8170".into(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        // Red on the left, blue on the right: upside down, red is on the right.
        let scans = runner.session_dir(&session.id).join("scans");
        std::fs::create_dir_all(&scans).unwrap();
        let scan = scans.join("scan_0001.png");
        let back_scan = scans.join("scan_0002.png");
        for path in [&scan, &back_scan] {
            RgbImage::from_fn(60, 80, |x, _| {
                if x < 30 {
                    Rgb([255, 0, 0])
                } else {
                    Rgb([0, 0, 255])
                }
            })
            .save(path)
            .unwrap();
        }
        let thumbs = runner.session_dir(&session.id).join("thumbs");
        let (thumb, preview) = imaging::make_derivatives(&scan, &thumbs, "a").unwrap();
        let (_, back_preview) = imaging::make_derivatives(&back_scan, &thumbs, "b").unwrap();
        let images = ItemImages {
            thumb: Some(thumb.clone()),
            preview: Some(preview.clone()),
            back_preview: Some(back_preview.clone()),
            ..Default::default()
        };
        let id = db
            .insert_item(
                &session.id,
                &scan.to_string_lossy(),
                Some(&back_scan.to_string_lossy()),
                &images,
                None,
            )
            .unwrap();
        db.claim_next(&session.id).unwrap();
        let raw = json!({"response": {"records": [{"_objects": [
            {"name": "Card", "_tags": {"Rotation": [{"name": "rotated_upside_down", "prob": 0.99}]}}]}]}});
        db.save_recognition(
            id,
            "tcg",
            &CardFields::default(),
            None,
            None,
            None,
            None,
            &raw,
            1,
            ItemStatus::Done,
        )
        .unwrap();
        db.set_hosted_images(id, &["https://i.example.com/old.jpg".into()])
            .unwrap();
        db.set_ebay_images(id, &["https://i.ebayimg.com/old.jpg".into()])
            .unwrap();

        let turned = runner.turn_item(id).unwrap();
        let new_preview = turned.preview_path.clone().unwrap();
        assert_ne!(new_preview, preview, "a new file, so no cached copy shows");
        assert!(!Path::new(&preview).exists() && !Path::new(&thumb).exists());
        let left = |p: &str| {
            imaging::open(Path::new(p))
                .unwrap()
                .to_rgb8()
                .get_pixel(2, 40)
                .0
        };
        assert!(left(&new_preview)[2] > 200, "blue on the left now");
        assert!(left(&turned.summary.thumb_path.clone().unwrap())[2] > 200);
        // The back wasn't read by Ximilar: it was fed the same way, so it turns too.
        let new_back = turned.back_preview_path.clone().unwrap();
        assert_ne!(new_back, back_preview);
        assert!(!Path::new(&back_preview).exists());
        assert!(
            left(&new_back)[2] > 200,
            "the back's blue is on the left now"
        );
        assert_eq!(left(&back_scan.to_string_lossy()), [0, 0, 255]);
        assert_eq!(
            left(&scan.to_string_lossy()),
            [0, 0, 255],
            "the scan is turned too"
        );
        let tag = &turned.recognition.unwrap()["response"]["records"][0]["_objects"][0]["_tags"]
            ["Rotation"][0];
        assert_eq!(
            (&tag["name"], &tag["found"]),
            (&json!("rotation_ok"), &json!("rotated_upside_down"))
        );
        assert!(
            turned.hosted_images.is_empty(),
            "exports upload the upright picture"
        );
        assert!(
            turned.ebay_images.is_empty(),
            "so do eBay drafts made or updated from now on"
        );
        // Turning several: a card already upright is left as it is.
        assert_eq!(runner.turn_items(&[id]).unwrap(), (0, 1));
        assert_eq!(db.item(id).unwrap().preview_path, turned.preview_path);
    }

    /// Without a connection the cards stay queued and the session pauses, saying why; it doesn't fail them.
    #[tokio::test(flavor = "multi_thread")]
    async fn no_connection_pauses_the_session() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["x.png", "y.png"] {
            RgbImage::from_pixel(100, 140, Rgb([1, 2, 3]))
                .save(dir.path().join(name))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let settings = Settings {
            // Nothing listens on port 9.
            api_base_url: "http://127.0.0.1:9".into(),
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("s.json"),
            settings,
            "token",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "T".into(),
                source_kind: SourceKind::Folder,
                source_ref: dir.path().to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        let s = loop {
            let s = db.session(&session.id).unwrap();
            if s.status == SessionStatus::Paused && s.counts.in_progress == 0 && s.counts.total == 2
            {
                break s;
            }
            assert!(started.elapsed() < Duration::from_secs(20), "{s:?}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        assert!(s.error.unwrap().contains("can’t be reached"));
        assert_eq!((s.counts.errors, s.counts.queued), (0, 2));
        assert!(runner.is_running(&session.id), "paused, not ended");
        runner.start(&session.id).unwrap();
        let resumed = db.session(&session.id).unwrap();
        assert_eq!(
            (resumed.status, resumed.error),
            (SessionStatus::Running, None)
        );
        runner.stop(&session.id).unwrap();
    }

    /// eBay's Inventory and Media APIs for two cards: the first is accepted, the second's offer is refused.
    async fn mock_ebay() -> MockServer {
        let server = MockServer::start().await;
        let ok = |status: u16, body: Value| ResponseTemplate::new(status).set_body_json(body);
        Mock::given(method("POST"))
            .and(path("/identity/v1/oauth2/token"))
            .respond_with(ok(
                200,
                json!({"access_token": "access", "expires_in": 7200}),
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/commerce/media/v1_beta/image/create_image_from_file"))
            .respond_with(ok(
                201,
                json!({"imageUrl": "https://i.example.com/card.jpg"}),
            ))
            .mount(&server)
            .await;
        let skus = |r: &Request| -> Vec<String> {
            let body: Value = serde_json::from_slice(&r.body).unwrap();
            body["requests"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["sku"].as_str().unwrap().to_string())
                .collect()
        };
        Mock::given(method("POST"))
            .and(path(
                "/sell/inventory/v1/bulk_create_or_replace_inventory_item",
            ))
            .respond_with(move |r: &Request| {
                let entries: Vec<Value> = skus(r)
                    .into_iter()
                    .map(|sku| json!({"statusCode": 200, "sku": sku, "locale": "en_US"}))
                    .collect();
                ResponseTemplate::new(207).set_body_json(json!({"responses": entries}))
            })
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/sell/inventory/v1/bulk_create_offer"))
            .respond_with(move |r: &Request| {
                let entries: Vec<Value> = skus(r)
                    .into_iter()
                    .enumerate()
                    .map(|(i, sku)| match i {
                        0 => json!({"statusCode": 200, "sku": sku, "offerId": "offer-1"}),
                        _ => json!({"statusCode": 400, "sku": sku,
                            "errors": [{"errorId": 25005, "message": "Invalid category."}]}),
                    })
                    .collect();
                ResponseTemplate::new(207).set_body_json(json!({"responses": entries}))
            })
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/sell/inventory/v1/offer/offer-1"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/sell/inventory/v1/bulk_publish_offer"))
            .respond_with(ok(
                207,
                json!({"responses": [{"statusCode": 200, "offerId": "offer-1", "listingId": "1100"}]}),
            ))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/sell/inventory/v1/offer/offer-1"))
            .respond_with(ok(
                200,
                json!({"offerId": "offer-1", "sku": "cl-1", "marketplaceId": "EBAY_US", "format": "FIXED_PRICE",
                    "status": "PUBLISHED", "availableQuantity": 1,
                    "listing": {"listingId": "1100", "listingStatus": "ACTIVE", "soldQuantity": 1}}),
            ))
            .mount(&server)
            .await;
        server
    }

    async fn wait_ebay(runner: &Runner, id: &str) {
        let started = Instant::now();
        while runner.ebay_job(id).is_some() {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "eBay job did not end"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// A finished session of two slabbed cards, and the app connected to the mock eBay.
    struct ToSell {
        runner: Arc<Runner>,
        db: Db,
        session: Session,
        first: i64,
        second: i64,
        _ximilar: MockServer,
        _dir: tempfile::TempDir,
    }

    async fn to_sell(ebay: &MockServer) -> ToSell {
        use crate::settings::{EbaySettings, Secret};

        let ximilar = mock_ximilar().await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for name in ["a", "b"] {
            RgbImage::from_pixel(630, 880, Rgb([20, 30, 200]))
                .save(cards.join(format!("{name}.png")))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let settings = Settings {
            api_base_url: ximilar.uri(),
            ebay: EbaySettings {
                app_id: "Demo-App".into(),
                ru_name: "Demo-RuName".into(),
                api_base: ebay.uri(),
                fulfillment_policy_id: "ship-1".into(),
                payment_policy_id: "pay-1".into(),
                return_policy_id: "return-1".into(),
                location_key: "home".into(),
                ..EbaySettings::default()
            },
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            settings,
            "token",
        ));
        store.set_secret(Secret::EbayCert, "cert").unwrap();
        store.set_secret(Secret::EbayRefresh, "refresh").unwrap();
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "To sell".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: SessionOptions::default(),
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(started.elapsed() < Duration::from_secs(30));
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let items = db.items(&session.id).unwrap();
        assert_eq!(items.len(), 2);
        ToSell {
            runner,
            db,
            session,
            first: items[0].id,
            second: items[1].id,
            _ximilar: ximilar,
            _dir: dir,
        }
    }

    /// A listing goes to eBay under the seller's own label and with a description in their wording; a label
    /// eBay already has an item under is never taken over, and a description eBay wouldn't take isn't sent.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_listing_takes_the_sellers_label_and_wording() {
        use crate::ebay::listing::CardCondition;
        use crate::ebay::sync::{DraftItem, Job};
        use crate::model::ListingPlan;

        let ebay = mock_ebay().await;
        Mock::given(method("GET"))
            .and(path("/sell/inventory/v1/inventory_item/TAKEN-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"sku": "TAKEN-1"})))
            .mount(&ebay)
            .await;
        let sale = to_sell(&ebay).await;
        let (runner, db, session) = (&sale.runner, &sale.db, &sale.session);
        let (first, second) = (sale.first, sale.second);
        let mut settings = runner.settings.get();
        settings.ebay.description = "Ships in a toploader & sleeve.\n\n{details}".into();
        runner.settings.update(settings).unwrap();
        let plan = |id: i64, plan: ListingPlan| db.set_ebay_plan(id, &plan, None).unwrap();
        let label = |sku: &str| ListingPlan {
            sku: sku.into(),
            ..Default::default()
        };
        plan(first, label("BOX1-001"));
        plan(second, label("TAKEN-1"));
        let drafts = |ids: &[i64]| Job::Drafts {
            items: ids
                .iter()
                .map(|&item_id| DraftItem {
                    item_id,
                    price: 10.0,
                })
                .collect(),
            condition: Some(CardCondition::NearMint),
        };
        let asked = |requests: &[Request], sku: &str| {
            let item = format!("/sell/inventory/v1/inventory_item/{sku}");
            requests.iter().filter(|r| r.url.path() == item).count()
        };
        let inventory = "/sell/inventory/v1/bulk_create_or_replace_inventory_item";

        runner
            .ebay_start(&session.id, drafts(&[first, second]))
            .unwrap();
        wait_ebay(runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(asked(&requests, "BOX1-001"), 1, "eBay is asked first");
        let sent = bodies(&requests, inventory);
        let entries = sent[0]["requests"].as_array().unwrap();
        assert_eq!(entries.len(), 1, "the other card's label is taken");
        assert_eq!(entries[0]["sku"], "BOX1-001");
        let description = entries[0]["product"]["description"].as_str().unwrap();
        assert!(
            description.starts_with("<p>Ships in a toploader &amp; sleeve.</p><p><b>2023 Pokemon"),
            "{description}"
        );
        let offers = bodies(&requests, "/sell/inventory/v1/bulk_create_offer");
        assert_eq!(offers[0]["requests"][0]["sku"], "BOX1-001");
        assert_eq!(offers[0]["requests"][0]["listingDescription"], description);
        assert_eq!(
            db.item(first).unwrap().ebay_sku.as_deref(),
            Some("BOX1-001")
        );
        let refused = db.item(second).unwrap();
        assert_eq!(refused.ebay_sku, None, "nothing of it went to eBay");
        assert_eq!(
            refused.summary.ebay.unwrap().error.as_deref(),
            Some("eBay already has an item with the label TAKEN-1: give this card another")
        );

        // Its listing keeps the label it was made under, whatever is asked for it since, and eBay isn't asked
        // again; the other card has a wording of its own now, which is too long once it is written out.
        plan(first, label("BOX1-009"));
        plan(
            second,
            ListingPlan {
                description: "&".repeat(1000),
                ..Default::default()
            },
        );
        runner
            .ebay_start(&session.id, drafts(&[first, second]))
            .unwrap();
        wait_ebay(runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(asked(&requests, "BOX1-001"), 1);
        assert_eq!(asked(&requests, "BOX1-009"), 0);
        let sent = bodies(&requests, inventory);
        let entries = sent[1]["requests"].as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["sku"], "BOX1-001");
        assert_eq!(
            db.item_summary(second)
                .unwrap()
                .ebay
                .unwrap()
                .error
                .as_deref(),
            Some("the description is longer than eBay takes (4000 characters with its markup)")
        );

        // With a wording that fits it is listed under Cardloader's own label, as a card without one is.
        plan(
            second,
            ListingPlan {
                description: "Only {name}, {set}".into(),
                ..Default::default()
            },
        );
        runner.ebay_start(&session.id, drafts(&[second])).unwrap();
        wait_ebay(runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        let sent = bodies(&requests, inventory);
        let entry = &sent[2]["requests"][0];
        assert!(entry["sku"].as_str().unwrap().starts_with("cl-"));
        assert_eq!(
            entry["product"]["description"],
            "<p>Only Charizard ex, Obsidian Flames</p>"
        );
    }

    /// A finished session's cards become eBay drafts, one is repriced, published, and read back as sold; the
    /// other is published to go live later.
    #[tokio::test(flavor = "multi_thread")]
    async fn ebay_listing_end_to_end() {
        use crate::ebay::listing::CardCondition;
        use crate::ebay::sync::{DraftItem, Job};

        let ebay = mock_ebay().await;
        let sale = to_sell(&ebay).await;
        let (runner, db, session) = (sale.runner.clone(), sale.db.clone(), sale.session.clone());
        let (first, second) = (sale.first, sale.second);

        let drafts = |prices: &[(i64, f64)]| Job::Drafts {
            items: prices
                .iter()
                .map(|&(item_id, price)| DraftItem { item_id, price })
                .collect(),
            condition: Some(CardCondition::NearMint),
        };
        assert!(runner
            .ebay_start(&session.id, drafts(&[(first, 12.5), (second, 30.0)]))
            .unwrap());
        wait_ebay(&runner, &session.id).await;

        let requests = ebay.received_requests().await.unwrap();
        let token = requests
            .iter()
            .find(|r| r.url.path() == "/identity/v1/oauth2/token")
            .unwrap();
        assert!(String::from_utf8_lossy(&token.body).contains("grant_type=refresh_token"));
        assert!(token.headers["authorization"]
            .to_str()
            .unwrap()
            .starts_with("Basic "));
        assert_eq!(
            bodies(
                &requests,
                "/commerce/media/v1_beta/image/create_image_from_file"
            )
            .len(),
            2,
            "one picture per card"
        );
        let inventory = bodies(
            &requests,
            "/sell/inventory/v1/bulk_create_or_replace_inventory_item",
        );
        let entry = &inventory[0]["requests"][0];
        assert_eq!(entry["condition"], "LIKE_NEW", "the cards are in PSA slabs");
        assert_eq!(
            entry["conditionDescriptors"],
            json!([{"name": "27501", "values": ["275010"]}, {"name": "27502", "values": ["275020"]},
                   {"name": "27503", "additionalInfo": "87654321"}])
        );
        assert_eq!(
            entry["product"]["imageUrls"],
            json!(["https://i.example.com/card.jpg"])
        );
        assert_eq!(entry["product"]["aspects"]["Game"], json!(["Pokémon TCG"]));
        assert_eq!(
            entry["product"]["title"],
            "2023 Pokemon Obsidian Flames Charizard ex #125 PSA 10"
        );
        let offers = bodies(&requests, "/sell/inventory/v1/bulk_create_offer");
        let offer = &offers[0]["requests"][0];
        assert_eq!(offer["pricingSummary"]["price"]["value"], "12.50");
        assert_eq!(offer["listingPolicies"]["fulfillmentPolicyId"], "ship-1");
        assert_eq!(offer["merchantLocationKey"], "home");
        assert_eq!(offer["categoryId"], "183454");

        let listing = db.item_summary(first).unwrap().ebay.unwrap();
        assert_eq!(
            (listing.status, listing.price),
            (Some(EbayStatus::Draft), Some(12.5))
        );
        let refused = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(refused.status, None);
        assert_eq!(refused.error.as_deref(), Some("Invalid category. (25005)"));
        assert_eq!(db.session(&session.id).unwrap().counts.ebay_drafts, 1);

        // A new price updates the offer, with the pictures already on eBay; the title is the one the user's
        // template makes by now.
        runner
            .settings
            .update(Settings {
                titles: vec![TitleTemplate {
                    name: "Name first".into(),
                    fields: vec![
                        TitleField::Name,
                        TitleField::Number,
                        TitleField::Set,
                        TitleField::Grade,
                    ],
                    ..Default::default()
                }],
                ..runner.settings.get()
            })
            .unwrap();
        runner
            .ebay_start(&session.id, drafts(&[(first, 15.0)]))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        let updates = bodies(&requests, "/sell/inventory/v1/offer/offer-1");
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0]["pricingSummary"]["price"]["value"], "15.00");
        let titles = |requests: &[wiremock::Request]| -> Vec<String> {
            bodies(
                requests,
                "/sell/inventory/v1/bulk_create_or_replace_inventory_item",
            )
            .iter()
            .map(|b| {
                b["requests"][0]["product"]["title"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect()
        };
        assert_eq!(
            titles(&requests)[1],
            "Charizard ex #125 Obsidian Flames PSA 10"
        );
        assert_eq!(
            bodies(
                &requests,
                "/commerce/media/v1_beta/image/create_image_from_file"
            )
            .len(),
            2
        );
        assert_eq!(
            requests
                .iter()
                .filter(|r| r.url.path() == "/identity/v1/oauth2/token")
                .count(),
            1,
            "the access token is reused"
        );

        // A title written for the card is the one listed, whatever the templates say.
        let listed = db.item_summary(first).unwrap();
        let own = ItemEdit {
            card: listed.card.clone(),
            price: listed.price,
            title: "  Charizard ex  Obsidian Flames PSA 10 GEM MINT ".into(),
            ..Default::default()
        };
        let saved = runner.edit_item(first, own, &Reviewer::User).unwrap();
        assert_eq!(
            saved.summary.title,
            "Charizard ex Obsidian Flames PSA 10 GEM MINT"
        );
        assert!(
            !saved.summary.edited,
            "a title isn't a correction of the card"
        );
        let too_long = ItemEdit {
            card: listed.card.clone(),
            title: "x".repeat(81),
            ..Default::default()
        };
        assert!(runner.edit_item(first, too_long, &Reviewer::User).is_err());
        runner
            .ebay_start(&session.id, drafts(&[(first, 15.0)]))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(
            titles(&requests)[2],
            "Charizard ex Obsidian Flames PSA 10 GEM MINT"
        );

        // What the user sets for the listing itself (a price of its own, Best Offer, a shipping policy) makes
        // the unpublished listing a changed one; eBay has it once it is updated there.
        let cfg = runner.settings.get().ebay;
        let changed = |id: i64| {
            let card = db.item_summary(id).unwrap();
            crate::ebay::listing::changed(&card, &runner.titles(&session.id), &cfg)
        };
        assert!(!changed(first), "eBay has it as it reads");
        let asks = |price: f64| {
            let plan = ListingPlan {
                price: Some(price),
                currency: "USD".into(),
                best_offer: true,
                accept_percent: Some(90.0),
                decline_percent: Some(70.0),
                shipping_policy: "ship-2".into(),
                shipping_site: "EBAY_US".into(),
                ..db.item_summary(first).unwrap().listing_plan
            };
            db.set_ebay_plan(first, &plan, None).unwrap();
        };
        asks(20.0);
        assert!(changed(first));
        runner
            .ebay_start(&session.id, Job::Update(vec![first, second]))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        let sent = bodies(&requests, "/sell/inventory/v1/offer/offer-1");
        assert_eq!(
            sent.len(),
            3,
            "the card eBay refused has no listing to update"
        );
        assert_eq!(sent[2]["pricingSummary"]["price"]["value"], "20.00");
        assert_eq!(
            sent[2]["listingPolicies"],
            json!({
                "fulfillmentPolicyId": "ship-2", "paymentPolicyId": "pay-1", "returnPolicyId": "return-1",
                "bestOfferTerms": {
                    "bestOfferEnabled": true,
                    "autoAcceptPrice": {"value": "18.00", "currency": "USD"},
                    "autoDeclinePrice": {"value": "14.00", "currency": "USD"},
                },
            })
        );
        let updated = db.item_summary(first).unwrap();
        assert_eq!(updated.ebay.unwrap().price, Some(20.0));
        assert_eq!(
            (updated.listing_plan.price, updated.listing_plan.best_offer),
            (None, true),
            "the offer's price is the one asked now"
        );
        assert!(!changed(first));
        // Changed again: publishing it sends eBay the listing first.
        asks(21.0);
        assert!(changed(first));

        // eBay refuses the only draft of a call with HTTP 400, and says why for the card: its reason is the
        // card's, not the raw answer, and the draft stays one to publish again.
        let refusal = || {
            Mock::given(method("POST"))
                .and(path("/sell/inventory/v1/bulk_publish_offer"))
                .respond_with(ResponseTemplate::new(400).set_body_json(
                    json!({"responses": [{"statusCode": 400, "offerId": "offer-1", "errors": [{
                        "errorId": 25002, "domain": "API_INVENTORY", "category": "REQUEST",
                        "message": "A user error has occurred. Herstellungsjahr enthält einen ungültigen Wert.",
                        "parameters": [{"name": "0", "value": "Herstellungsjahr enthält einen ungültigen Wert."}],
                    }]}]}),
                ))
                .up_to_n_times(1)
                .with_priority(1)
        };
        let publish = |items: Option<Vec<i64>>, start| Job::Publish { items, start };
        refusal().mount(&ebay).await;
        runner.ebay_start(&session.id, publish(None, None)).unwrap();
        wait_ebay(&runner, &session.id).await;
        let refused = db.item_summary(first).unwrap().ebay.unwrap();
        assert_eq!(refused.status, Some(EbayStatus::Draft));
        assert_eq!(
            refused.error.as_deref(),
            Some("A user error has occurred. Herstellungsjahr enthält einen ungültigen Wert. (25002)")
        );
        assert_eq!(db.session(&session.id).unwrap().ebay_error, None);
        assert_eq!(refused.price, Some(21.0), "updated before it was published");
        assert!(!changed(first));

        // Published to go live later and refused again: the offer got its start before eBay looked at it, so
        // the draft keeps one, and publishing it for now takes that off first.
        let whole_seconds = |t: chrono::DateTime<chrono::Utc>| {
            chrono::DateTime::from_timestamp(t.timestamp(), 0).unwrap()
        };
        let in_two_days = whole_seconds(chrono::Utc::now() + chrono::TimeDelta::days(2));
        let theirs = |t: chrono::DateTime<chrono::Utc>| crate::ebay::listing::start_date(t);
        let ours = |t: chrono::DateTime<chrono::Utc>| {
            t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
        };
        let updates = |requests: &[wiremock::Request]| -> Vec<Value> {
            bodies(requests, "/sell/inventory/v1/offer/offer-1")
                .into_iter()
                .filter(|body| !body.is_null())
                .collect()
        };
        refusal().mount(&ebay).await;
        runner
            .ebay_start(&session.id, publish(None, Some(in_two_days)))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let refused = db.item_summary(first).unwrap().ebay.unwrap();
        assert_eq!(refused.status, Some(EbayStatus::Draft));
        assert_eq!(refused.starts_at, Some(ours(in_two_days)));
        assert!(refused.error.is_some());
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(
            updates(&requests).last().unwrap(),
            &json!({"availableQuantity": 1, "listingStartDate": theirs(in_two_days)}),
            "the offer as eBay has it, with the start"
        );

        runner.ebay_start(&session.id, publish(None, None)).unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        let published = bodies(&requests, "/sell/inventory/v1/bulk_publish_offer");
        assert_eq!(published.len(), 3);
        assert_eq!(published[2]["requests"], json!([{"offerId": "offer-1"}]));
        assert_eq!(
            updates(&requests).last().unwrap(),
            &json!({"availableQuantity": 1}),
            "the start came off"
        );
        let listing = db.item_summary(first).unwrap().ebay.unwrap();
        assert_eq!(listing.status, Some(EbayStatus::Listed));
        assert_eq!(listing.starts_at, None);
        assert_eq!(listing.listing_id.as_deref(), Some("1100"));
        assert_eq!(listing.price, Some(21.0));

        runner
            .ebay_start(&session.id, Job::Refresh { force: true })
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let session = db.session(&session.id).unwrap();
        assert_eq!(
            db.item_summary(first).unwrap().ebay.unwrap().status,
            Some(EbayStatus::Sold)
        );
        assert_eq!(session.counts.ebay_sold, 1);
        assert!(session.ebay_checked_at.is_some());
        assert_eq!(session.ebay_error, None);

        // On ebay.de: German item specifics and header, euros, a SKU of its own, and the offer kept as the site's.
        let mut on_de = runner.settings.get();
        on_de.ebay.marketplace = "EBAY_DE".into();
        on_de.ebay.fulfillment_policy_id = "de-ship".into();
        on_de.ebay.payment_policy_id = "de-pay".into();
        on_de.ebay.return_policy_id = "de-return".into();
        runner.settings.update(on_de).unwrap();
        runner
            .ebay_start(&session.id, drafts(&[(second, 27.0)]))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        let german = requests
            .iter()
            .rfind(|r| r.url.path() == "/sell/inventory/v1/bulk_create_or_replace_inventory_item")
            .unwrap();
        assert_eq!(german.headers["content-language"], "de-DE");
        assert_eq!(german.headers["x-ebay-c-marketplace-id"], "EBAY_DE");
        let entry = &serde_json::from_slice::<Value>(&german.body).unwrap()["requests"][0];
        assert_eq!(entry["locale"], "de_DE");
        assert_eq!(entry["product"]["aspects"]["Spiel"], json!(["Pokémon TCG"]));
        assert!(entry["sku"].as_str().unwrap().contains("-de-"));
        let offers = bodies(&requests, "/sell/inventory/v1/bulk_create_offer");
        let offer = &offers.last().unwrap()["requests"][0];
        assert_eq!(offer["marketplaceId"], "EBAY_DE");
        assert_eq!(offer["listingPolicies"]["fulfillmentPolicyId"], "de-ship");
        assert_eq!(
            offer["pricingSummary"]["price"],
            json!({"value": "27.00", "currency": "EUR"})
        );
        let listing = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(
            (listing.status, &*listing.marketplace, &*listing.currency),
            (Some(EbayStatus::Draft), "EBAY_DE", "EUR")
        );

        // Back on ebay.com, that card stays where its offer is until it is removed there.
        let mut on_us = runner.settings.get();
        on_us.ebay.marketplace = "EBAY_US".into();
        runner.settings.update(on_us).unwrap();
        assert_eq!(
            runner.settings.get().ebay.fulfillment_policy_id,
            "",
            "ebay.de's policies went"
        );
        let mut on_us = runner.settings.get();
        on_us.ebay.fulfillment_policy_id = "ship-1".into();
        on_us.ebay.payment_policy_id = "pay-1".into();
        on_us.ebay.return_policy_id = "return-1".into();
        runner.settings.update(on_us).unwrap();
        runner
            .ebay_start(&session.id, drafts(&[(second, 30.0)]))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let listing = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(listing.marketplace, "EBAY_DE");
        assert_eq!(
            listing.error.as_deref(),
            Some("this card is on ebay.de: remove it there first to list it on ebay.com")
        );

        // Its listing on ebay.de is published to go live in two days: the offer gets the start, then is published.
        let mut on_de = runner.settings.get();
        on_de.ebay.marketplace = "EBAY_DE".into();
        on_de.ebay.fulfillment_policy_id = "de-ship".into();
        on_de.ebay.payment_policy_id = "de-pay".into();
        on_de.ebay.return_policy_id = "de-return".into();
        runner.settings.update(on_de).unwrap();
        let count = |requests: &[wiremock::Request], p: &str| bodies(requests, p).len();
        let published = "/sell/inventory/v1/bulk_publish_offer";
        runner
            .ebay_start(&session.id, publish(Some(vec![second]), Some(in_two_days)))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(count(&requests, published), 4);
        assert_eq!(
            updates(&requests).last().unwrap()["listingStartDate"],
            theirs(in_two_days)
        );
        let listing = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(
            (listing.status, listing.starts_at, listing.error),
            (Some(EbayStatus::Scheduled), Some(ours(in_two_days)), None)
        );
        assert_eq!(listing.listing_id.as_deref(), Some("1100"));
        assert_eq!(db.session(&session.id).unwrap().counts.ebay_scheduled, 1);

        // Read back before its start it stays scheduled, whatever eBay calls a listing that waits. (Twice: by
        // the refresh, and when it is moved. A scoped mock can't be used: wiremock sorts its mocks by priority
        // and a guard then switches off another one.)
        Mock::given(method("GET"))
            .and(path("/sell/inventory/v1/offer/offer-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "offerId": "offer-1", "status": "PUBLISHED", "availableQuantity": 1,
                "listingStartDate": theirs(in_two_days),
                "listing": {"listingId": "1100", "listingStatus": "NOT_LISTED"},
            })))
            .up_to_n_times(2)
            .with_priority(1)
            .mount(&ebay)
            .await;
        let refresh = || Job::Refresh { force: true };
        runner.ebay_start(&session.id, refresh()).unwrap();
        wait_ebay(&runner, &session.id).await;
        let listing = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(
            (listing.status, listing.starts_at),
            (Some(EbayStatus::Scheduled), Some(ours(in_two_days)))
        );

        // Prepared again at a new price: the listing is changed, and the offer that replaces it has its start.
        runner
            .ebay_start(&session.id, drafts(&[(second, 31.0)]))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        let update = updates(&requests).pop().unwrap();
        assert_eq!(update["pricingSummary"]["price"]["value"], "31.00");
        assert_eq!(update["listingStartDate"], theirs(in_two_days));
        let listing = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(
            (listing.status, listing.price, listing.starts_at),
            (
                Some(EbayStatus::Scheduled),
                Some(31.0),
                Some(ours(in_two_days))
            )
        );

        // Moved to another start: only the offer changes, nothing is published again.
        let in_three_days = in_two_days + chrono::TimeDelta::days(1);
        runner
            .ebay_start(
                &session.id,
                publish(Some(vec![second]), Some(in_three_days)),
            )
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(count(&requests, published), 4);
        assert_eq!(
            updates(&requests).last().unwrap(),
            &json!({"availableQuantity": 1, "listingStartDate": theirs(in_three_days)})
        );
        let moved = updates(&requests).len();
        assert_eq!(
            db.item_summary(second).unwrap().ebay.unwrap().starts_at,
            Some(ours(in_three_days))
        );
        // Publishing the session's listings leaves a scheduled one where it is.
        runner
            .ebay_start(&session.id, publish(None, Some(in_two_days)))
            .unwrap();
        wait_ebay(&runner, &session.id).await;
        let requests = ebay.received_requests().await.unwrap();
        assert_eq!(
            (updates(&requests).len(), count(&requests, published)),
            (moved, 4)
        );

        // It went live and sold: no longer scheduled.
        runner.ebay_start(&session.id, refresh()).unwrap();
        wait_ebay(&runner, &session.id).await;
        let listing = db.item_summary(second).unwrap().ebay.unwrap();
        assert_eq!(
            (listing.status, listing.starts_at),
            (Some(EbayStatus::Sold), None)
        );
        let counts = db.session(&session.id).unwrap().counts;
        assert_eq!((counts.ebay_scheduled, counts.ebay_sold), (0, 2));
    }

    /// A finished session as Whatnot's CSV: pictures go to ImgBB once, and the rows follow Whatnot's template.
    #[tokio::test(flavor = "multi_thread")]
    async fn whatnot_export_uploads_pictures_once() {
        use crate::market::whatnot::{self, ListingType, Options};
        use crate::market::PricedItem;
        use crate::settings::Secret;

        let ximilar = mock_ximilar().await;
        let imgbb = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/1/upload"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"data": {"url": "https://i.ibb.co/x/card.jpg"}, "success": true}),
            ))
            .mount(&imgbb)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for name in ["a_front", "a_back"] {
            RgbImage::from_pixel(630, 880, Rgb([90, 30, 20]))
                .save(cards.join(format!("{name}.png")))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let settings = Settings {
            api_base_url: ximilar.uri(),
            image_host_base: imgbb.uri(),
            ..Settings::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            settings,
            "token",
        ));
        store.set_secret(Secret::ImgbbKey, "key").unwrap();
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let session = db
            .create_session(&NewSession {
                name: "Show".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: SessionOptions {
                    pairing: Pairing::FrontBack,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        while runner.is_running(&session.id) {
            assert!(started.elapsed() < Duration::from_secs(30));
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let item = db.items(&session.id).unwrap()[0].id;
        let options = Options {
            listing_type: ListingType::Auction,
            shipping_profile: "0-1 oz".into(),
            offerable: false,
            condition: CardCondition::NearMint,
            upload_images: true,
        };
        let priced = [PricedItem {
            item_id: item,
            price: 12.5,
        }];
        let cancel = CancellationToken::new();
        let steps = Mutex::new(Vec::new());
        let (text, export) = whatnot::export(&runner, &priced, &options, &cancel, |done, total| {
            steps.lock().unwrap().push((done, total))
        })
        .await
        .unwrap();
        assert_eq!((export.rows, export.without_images), (1, 0));
        assert_eq!(steps.into_inner().unwrap(), vec![(1, 1)]);
        let mut rows = csv::Reader::from_reader(text.as_bytes());
        let row = rows.records().next().unwrap().unwrap();
        assert_eq!(&row[0], "Trading Card Games");
        assert_eq!(&row[1], "Pokémon Cards");
        assert_eq!(
            &row[2],
            "2023 Pokemon Obsidian Flames Charizard ex #125 PSA 10"
        );
        assert_eq!((&row[5], &row[6], &row[10]), ("Auction", "13", "Graded"));
        assert_eq!(
            (&row[13], &row[14]),
            ("https://i.ibb.co/x/card.jpg", "https://i.ibb.co/x/card.jpg")
        );
        assert_eq!(
            imgbb.received_requests().await.unwrap().len(),
            2,
            "front and back"
        );

        // Exported again: the pictures are on ImgBB already.
        let (_, again) = whatnot::export(&runner, &priced, &options, &cancel, |_, _| {})
            .await
            .unwrap();
        assert_eq!(again.without_images, 0);
        assert_eq!(imgbb.received_requests().await.unwrap().len(), 2);
    }

    fn test_runner(dir: &Path, api_base: &str, db: &Db) -> Arc<Runner> {
        let store = Arc::new(SettingsStore::for_test(
            dir.join("settings.json"),
            Settings {
                api_base_url: api_base.into(),
                ..Settings::default()
            },
            "token",
        ));
        Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.join("data"),
        )
    }

    async fn wait_run(runner: &Runner, id: &str) {
        let started = Instant::now();
        while runner.is_running(id) {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "run did not finish"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// More cards than one flush uploads images of: the last pass of a synced run uploads every image, and so
    /// does Upload for a session that didn't sync.
    #[tokio::test(flavor = "multi_thread")]
    async fn every_image_reaches_cards_cloud() {
        let server = mock_ximilar().await;
        let dir = tempfile::tempdir().unwrap();
        let cards = 60;
        let mut text = String::from("Image,Name,Price\n");
        for i in 0..cards {
            RgbImage::from_pixel(60, 84, Rgb([i as u8, 90, 200]))
                .save(dir.path().join(format!("{i}.png")))
                .unwrap();
            text.push_str(&format!("{i}.png,Card {i},1.5\n"));
        }
        let csv = dir.path().join("cards.csv");
        std::fs::write(&csv, text).unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let images = || async {
            bodies(
                &server.received_requests().await.unwrap(),
                "/cards-cloud/v2/session/remote-1/images/",
            )
            .len()
        };

        for sync_remote in [true, false] {
            let session = db
                .create_session(&NewSession {
                    name: "Inventory".into(),
                    source_kind: SourceKind::Csv,
                    source_ref: csv.to_string_lossy().into_owned(),
                    id_mode: IdMode::Tcg,
                    options: SessionOptions {
                        sync_remote,
                        ..SessionOptions::default()
                    },
                })
                .unwrap();
            let rows = source::csv_file::read(&csv).unwrap().rows;
            assert_eq!(
                runner.import_rows(&session.id, rows, false).await.unwrap(),
                cards
            );
            let before = images().await;
            runner.start(&session.id).unwrap();
            wait_run(&runner, &session.id).await;
            if !sync_remote {
                assert_eq!(images().await, before);
                runner.sync_now(&session.id).unwrap();
                runner.wait_idle(&session.id).await;
            }
            assert_eq!(images().await - before, cards, "sync_remote: {sync_remote}");
            let s = db.session(&session.id).unwrap();
            assert_eq!(s.counts.synced, cards as i64);
            assert_eq!(s.sync_error, None);
        }
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            bodies(&requests, "/cards-cloud/v2/session/remote-1/close/").len(),
            2
        );
    }

    /// Upload waits between its attempts while Cards Cloud is busy (429) instead of spending them at once.
    #[tokio::test(flavor = "multi_thread")]
    async fn upload_backs_off_while_cards_cloud_is_busy() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/cards-cloud/v2/session/"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"id": "remote-1", "status": "live"})),
            )
            .mount(&server)
            .await;
        let rows = "/cards-cloud/v2/session/remote-1/identifications/";
        Mock::given(method("POST"))
            .and(path(rows))
            .respond_with(ResponseTemplate::new(429).set_body_json(json!({"detail": "Slow down."})))
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = db
            .create_session(&NewSession {
                name: "Busy".into(),
                source_kind: SourceKind::Folder,
                source_ref: dir.path().to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        let id = db
            .insert_item(&session.id, "/a.png", None, &ItemImages::default(), None)
            .unwrap();
        db.claim_next(&session.id).unwrap();
        let card = CardFields {
            name: "Mew".into(),
            ..Default::default()
        };
        db.save_recognition(
            id,
            "tcg",
            &card,
            None,
            None,
            None,
            None,
            &Value::Null,
            1,
            ItemStatus::Done,
        )
        .unwrap();

        runner.sync_now(&session.id).unwrap();
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let attempts = server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.url.path() == rows)
            .count();
        assert_eq!(attempts, 1, "the next attempt waits");
        let error = db.session(&session.id).unwrap().sync_error.unwrap();
        assert!(error.contains("retrying"), "{error}");
        runner.stop(&session.id).unwrap();
        runner.wait_idle(&session.id).await;
        assert!(!runner.busy());
    }

    /// A grading job Ximilar no longer knows (404) fails its card: the run ends instead of polling forever.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_lost_grading_job_fails_its_card() {
        let server = mock_ximilar().await;
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-1/status"))
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({"detail": "Not found."})))
            .with_priority(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
            .save(cards.join("a.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = db
            .create_session(&NewSession {
                name: "Graded".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions {
                    grading: GradingMode::Grade,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        let item = &db.items(&session.id).unwrap()[0];
        assert_eq!(item.status, ItemStatus::Error);
        let error = item.error.as_deref().unwrap();
        assert!(error.starts_with("grading: HTTP 404"), "{error}");
    }

    /// Crop jobs (`job-crop`, apart from grading's `job-1`) whose pictures are a 63×88 WebP of each side.
    async fn mock_crops(server: &MockServer) {
        let mut webp = Vec::new();
        image::DynamicImage::ImageRgb8(RgbImage::from_pixel(63, 88, Rgb([10, 120, 200])))
            .write_to(
                &mut std::io::Cursor::new(&mut webp),
                image::ImageFormat::WebP,
            )
            .unwrap();
        Mock::given(method("GET"))
            .and(path("/files/crop.webp"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(webp))
            .mount(server)
            .await;
        Mock::given(method("POST"))
            .and(path("/account/v2/request/"))
            .and(wiremock::matchers::body_partial_json(
                json!({"endpoint": "crop_level"}),
            ))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"id": "job-crop", "status": "CREATED"})),
            )
            .with_priority(1)
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-crop/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "DONE"})))
            .mount(server)
            .await;
        let crop = format!("{}/files/crop.webp", server.uri());
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-crop"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "job-crop", "status": "DONE",
                "response": {"type": "card-grader", "endpoint": "crop_level", "records": [
                    {"_id": "front", "_status": {"code": 200, "text": "OK"}, "_img_url": crop, "_width": 63, "_height": 88},
                    {"_id": "back", "_status": {"code": 200, "text": "OK"}, "_img_url": crop, "_width": 63, "_height": 88}]}})))
            .mount(server)
            .await;
    }

    /// A crop-only session: no identification, one crop_level job per card with both sides, the crops saved as JPEGs
    /// named after the card's files in the chosen folder (next to a file of that name from elsewhere, and over the
    /// card's own when it is cropped again), and nothing to review.
    #[tokio::test(flavor = "multi_thread")]
    async fn crop_session_end_to_end() {
        let server = mock_ximilar().await;
        mock_crops(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        let crops = dir.path().join("crops");
        std::fs::create_dir_all(&cards).unwrap();
        std::fs::create_dir_all(&crops).unwrap();
        for name in ["a.png", "b.png"] {
            RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
                .save(cards.join(name))
                .unwrap();
        }
        std::fs::write(crops.join("a.jpg"), b"someone else's").unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = db
            .create_session(&NewSession {
                name: "Crops".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: SessionOptions {
                    task: Task::Crop,
                    crop_folder: crops.to_string_lossy().into_owned(),
                    pairing: Pairing::FrontBack,
                    sync_remote: true,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        assert_eq!(
            (s.counts.done, s.counts.to_review, s.counts.calls),
            (1, 0, 1)
        );
        let requests = server.received_requests().await.unwrap();
        for p in [
            "/collectibles/v2/analyze",
            "/collectibles/v2/tcg_id",
            "/cards-cloud/v2/session/",
        ] {
            assert!(bodies(&requests, p).is_empty(), "{p} was called");
        }
        let jobs = bodies(&requests, "/account/v2/request/");
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0]["endpoint"], "crop_level");
        assert_eq!(jobs[0]["records"].as_array().unwrap().len(), 2);
        assert_eq!(jobs[0]["records"][0]["level"], true);

        let item = db.items(&session.id).unwrap()[0].clone();
        let detail = db.item(item.id).unwrap();
        let expected = [crops.join("a_2.jpg"), crops.join("b.jpg")];
        assert_eq!(
            detail.crop_images,
            expected
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        );
        for p in &expected {
            assert_eq!(image::image_dimensions(p).unwrap(), (63, 88));
        }
        assert_eq!(
            std::fs::read(crops.join("a.jpg")).unwrap(),
            b"someone else's"
        );
        assert!(detail.analyzed_at.is_some());

        // Cropping the card again writes over its own crops.
        db.requeue(&session.id, Some(&[item.id])).unwrap();
        runner.analyse_queued(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        assert_eq!(db.item(item.id).unwrap().crop_images, detail.crop_images);
        assert!(!crops.join("a_3.jpg").exists());
    }

    /// A session that identifies, grades and saves crops: three calls per card, the card done once both jobs are in,
    /// its crops in the session's own folder when none was chosen. A front without a back gets one crop.
    #[tokio::test(flavor = "multi_thread")]
    async fn identified_graded_and_cropped() {
        let server = mock_ximilar().await;
        mock_crops(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
            .save(cards.join("charizard.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = db
            .create_session(&NewSession {
                name: "All of it".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions {
                    grading: GradingMode::Grade,
                    save_crops: true,
                    crop_level: false,
                    crop_format: CropFormat::Png,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        assert_eq!((s.counts.done, s.counts.calls), (1, 3));
        let requests = server.received_requests().await.unwrap();
        let jobs = bodies(&requests, "/account/v2/request/");
        let endpoints: Vec<&str> = jobs
            .iter()
            .map(|j| j["endpoint"].as_str().unwrap())
            .collect();
        assert_eq!(endpoints, ["grade", "crop_level"]);
        assert_eq!(jobs[1]["records"].as_array().unwrap().len(), 1);
        assert_eq!(jobs[1]["records"][0]["level"], false);
        let item = &db.items(&session.id).unwrap()[0];
        assert_eq!(item.card.name, "Charizard ex");
        assert_eq!(item.grade, Some(7.5));
        let detail = db.item(item.id).unwrap();
        let crop = runner
            .session_dir(&session.id)
            .join("crops")
            .join("charizard.png");
        // The mock always answers with two sides; only the front was sent.
        assert_eq!(detail.crop_images[0], crop.to_string_lossy());
        assert_eq!(
            image::ImageFormat::from_path(&crop).ok(),
            Some(image::ImageFormat::Png)
        );
        assert_eq!(
            image::guess_format(&std::fs::read(&crop).unwrap()).unwrap(),
            image::ImageFormat::Png,
            "the session's file type"
        );
        assert_eq!(
            detail.grading_images.len(),
            1,
            "the grading overlay stays apart"
        );
    }

    /// One card of a session that identifies, grades and saves crops (`name`), in a folder of its own.
    fn one_card_session(db: &Db, dir: &Path, name: &str, grading: GradingMode) -> Session {
        let cards = dir.join(name);
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
            .save(cards.join("charizard.png"))
            .unwrap();
        db.create_session(&NewSession {
            name: name.into(),
            source_kind: SourceKind::Folder,
            source_ref: cards.to_string_lossy().into_owned(),
            id_mode: IdMode::Tcg,
            options: SessionOptions {
                grading,
                save_crops: true,
                ..SessionOptions::default()
            },
        })
        .unwrap()
    }

    /// A crop that fails while the card's grading is still out fails only the crop: the grade comes in on a later
    /// poll, and the card says what went wrong.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_failed_crop_keeps_the_grade() {
        let server = mock_ximilar().await;
        // The grading isn't ready on the first poll; the crop is, without the back.
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-1/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "PROCESSING"})))
            .up_to_n_times(1)
            .with_priority(1)
            .mount(&server)
            .await;
        let crop = format!("{}/files/crop.webp", server.uri());
        Mock::given(method("GET"))
            .and(path("/account/v2/request/job-crop"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"id": "job-crop", "status": "DONE",
                "response": {"type": "card-grader", "endpoint": "crop_level", "records": [
                    {"_id": "front", "_status": {"code": 200, "text": "OK"}, "_img_url": crop},
                    {"_id": "back", "_status": {"code": 400, "text": "No card detected"}}]}}),
            ))
            .with_priority(1)
            .mount(&server)
            .await;
        mock_crops(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = one_card_session(&db, dir.path(), "half", GradingMode::Grade);
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let item = db.items(&session.id).unwrap()[0].clone();
        assert_eq!(item.status, ItemStatus::Error);
        assert_eq!(item.error.as_deref(), Some("crop: back: No card detected"));
        assert_eq!(item.grade, Some(7.5), "the grading still came in");
        let detail = db.item(item.id).unwrap();
        assert_eq!(detail.crop_images.len(), 1, "the front was cropped");
        assert_eq!(detail.grading_images.len(), 1);
        assert!(db.jobs(&session.id).unwrap().is_empty());
    }

    /// A pass cut short after the card was identified (here the crop is refused for the token) leaves the card in
    /// the queue owing its crop: the next run submits the crop and doesn't identify the card again.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_card_goes_on_at_the_stage_it_owes() {
        let server = mock_ximilar().await;
        Mock::given(method("POST"))
            .and(path("/account/v2/request/"))
            .and(wiremock::matchers::body_partial_json(
                json!({"endpoint": "crop_level"}),
            ))
            .respond_with(
                ResponseTemplate::new(401).set_body_json(json!({"detail": "Invalid token."})),
            )
            .up_to_n_times(1)
            .with_priority(1)
            .mount(&server)
            .await;
        mock_crops(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = one_card_session(&db, dir.path(), "owing", GradingMode::Off);
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Failed, "{s:?}");
        let item = db.items(&session.id).unwrap()[0].clone();
        assert_eq!(item.status, ItemStatus::Queued);
        assert_eq!(item.card.name, "Charizard ex", "its identification is kept");
        assert_eq!(db.stage(item.id).unwrap(), Some(Stage::Crop));

        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            bodies(&requests, "/collectibles/v2/tcg_id").len(),
            1,
            "identified once"
        );
        let detail = db.item(item.id).unwrap();
        assert_eq!(detail.summary.status, ItemStatus::Done);
        assert_eq!(detail.crop_images.len(), 2);
        assert_eq!(db.stage(item.id).unwrap(), None);
        // One identification, one crop job: the refused call isn't counted.
        assert_eq!(detail.calls, 2);
    }

    /// A crop session of the local model: it says where the card is, Cardloader cuts it out of the scan,
    /// straightened. Nothing calls Ximilar, so no token is needed.
    #[tokio::test(flavor = "multi_thread")]
    async fn local_crop_session_without_a_token() {
        use crate::crop::tests::{card_on_table, quarters};
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        // A card lying tilted on a table.
        let (picture, corners) = card_on_table(400, 300, 20.0);
        picture.save(cards.join("table.png")).unwrap();
        let db = Db::memory().unwrap();
        let store = Arc::new(SettingsStore::for_test(
            dir.path().join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                ..Settings::default()
            },
            "",
        ));
        let runner = Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.path().join("data"),
        );
        let out = dir.path().join("out");
        let options = SessionOptions {
            task: Task::Crop,
            crop_engine: Some(Engine::Local),
            crop_folder: out.to_string_lossy().into_owned(),
            crop_format: CropFormat::Png,
            ..SessionOptions::default()
        };
        assert!(!options.uses_api() && options.uses_local());
        let session = db
            .create_session(&NewSession {
                name: "Cut here".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options,
            })
            .unwrap();
        let err = runner.start(&session.id).unwrap_err();
        assert!(err.to_string().contains("isn't downloaded"), "{err}");

        // In thousandths of the picture, and with the corners' names mixed up, as a small model gives them.
        let at = |n: usize| {
            let [x, y] = corners[n];
            format!("[{}, {}]", (x / 0.4).round(), (y / 0.3).round())
        };
        crate::local::testing::install_fake(
            &runner.local,
            &format!(
                r#"{{"top_left": {}, "top_right": {}, "bottom_right": {}, "bottom_left": {}}}"#,
                at(2),
                at(3),
                at(0),
                at(1)
            ),
        );
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        let item = db.item(db.items(&session.id).unwrap()[0].id).unwrap();
        assert_eq!(item.summary.status, ItemStatus::Done, "{:?}", item.summary);
        assert_eq!(item.calls, 0);
        assert_eq!(item.summary.id_type, None, "cropped, never identified");
        let file = out.join("table.png");
        assert_eq!(item.crop_images, [file.to_string_lossy().into_owned()]);
        let cut = image::open(&file).unwrap();
        assert!(
            cut.width().abs_diff(100) <= 2 && cut.height().abs_diff(140) <= 2,
            "{}×{}",
            cut.width(),
            cut.height()
        );
        // The card as it lies, straightened: its own quarters, none of the table.
        let want = [[220, 30, 30], [30, 200, 30], [30, 30, 220], [240, 240, 240]];
        for (got, want) in quarters(&cut).into_iter().zip(want) {
            assert!(
                got.iter().zip(want).all(|(a, b)| a.abs_diff(b) < 12),
                "{got:?} for {want:?}"
            );
        }
        let record = item.crop.clone().unwrap();
        assert_eq!(record["endpoint"], CUT_ENDPOINT);
        let engine = format!("local/{}", crate::local::catalog::DEFAULT_MODEL);
        assert_eq!(record["engine"], engine.as_str());
        let side = &record["response"]["records"][0];
        assert_eq!(side["_id"], "front");
        assert_eq!(side["corners"].as_array().unwrap().len(), 4);
        assert_eq!(side["turned"], false);
        assert_eq!(record["answers"].as_array().unwrap().len(), 1);
    }

    /// An LLM service at `base` with a key for it, and nothing else: no Ximilar token, no model on the disk.
    fn llm_runner(dir: &Path, base: &str, service: LlmService, db: &Db) -> Arc<Runner> {
        let llm = crate::settings::LlmSettings {
            api_base: base.into(),
            ..Default::default()
        };
        let store = Arc::new(SettingsStore::for_test(
            dir.join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                llm,
                ..Settings::default()
            },
            "",
        ));
        store
            .set_secret(Secret::LlmKey(service), "test-key")
            .unwrap();
        Runner::new(
            None,
            Arc::new(Recorder::default()),
            db.clone(),
            store,
            dir.join("data"),
        )
    }

    fn llm_session(db: &Db, cards: &Path, id_mode: IdMode, options: SessionOptions) -> Session {
        db.create_session(&NewSession {
            name: "By an LLM".into(),
            source_kind: SourceKind::Folder,
            source_ref: cards.to_string_lossy().into_owned(),
            id_mode,
            options,
        })
        .unwrap()
    }

    /// A session an LLM service identifies, grades and crops, front and back, without a Ximilar token: each stage is
    /// one question, the model is the session's, and the tokens of all of them are counted.
    #[tokio::test(flavor = "multi_thread")]
    async fn llm_session_end_to_end() {
        use crate::crop::tests::{card_on_table, quarters};
        use crate::llm::tests::{asked, reply_of};
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        // Scans larger than the pictures sent: corners are found on those and cut from these.
        let (picture, corners) = card_on_table(400, 300, 20.0);
        let scan = picture.resize_exact(2400, 1800, image::imageops::FilterType::Nearest);
        for name in ["a_back", "a_front"] {
            scan.save(cards.join(format!("{name}.png"))).unwrap();
        }
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/responses"))
            .respond_with(move |request: &wiremock::Request| {
                let (answer, input, output) = match asked(request).as_str() {
                    "card" => (
                        json!({"note": "the back's number", "name": "Michael Jordan", "card_number": "57",
                               "set_name": "1986 Fleer", "set_code": "", "year": "1986-87", "game": "Basketball",
                               "variant": "", "brand": "Fleer", "team": "Chicago Bulls", "serial": "",
                               "features": "RC", "slab": {"company": "", "grade": "", "certificate": ""},
                               "listing_title": "1986-87 Fleer Michael Jordan RC Chicago Bulls #57",
                               "certainty": "high"}),
                        3000,
                        200,
                    ),
                    "grade" => {
                        let side = json!({"shown": true, "corners": 8, "edges": 8.5, "surface": 9, "centering": 9});
                        (
                            json!({"note": "soft corners", "front": side, "back": side}),
                            5000,
                            300,
                        )
                    }
                    "corners" => {
                        // In the pixels of the picture sent: 1024 wide, as its label says.
                        let body = String::from_utf8(request.body.clone()).unwrap();
                        assert!(body.contains("1024 × 768 pixels"));
                        let at = |n: usize| {
                            let [x, y] = corners[n];
                            json!({"x": x * 2.56, "y": y * 2.56})
                        };
                        let side = json!({"shown": true, "top_left": at(0), "top_right": at(1),
                                          "bottom_right": at(2), "bottom_left": at(3)});
                        (
                            json!({"note": "tilted", "front": side, "back": side}),
                            2000,
                            100,
                        )
                    }
                    other => panic!("asked {other:?}"),
                };
                ResponseTemplate::new(200).set_body_json(reply_of(
                    LlmService::OpenRouter,
                    &answer,
                    input,
                    output,
                ))
            })
            .mount(&server)
            .await;

        let db = Db::memory().unwrap();
        let runner = llm_runner(dir.path(), &server.uri(), LlmService::OpenRouter, &db);
        let out = dir.path().join("out");
        let options = SessionOptions {
            engine: Engine::Llm,
            llm_service: LlmService::OpenRouter,
            llm_model: "google/gemini-3.8-flash".into(),
            grading: GradingMode::Grade,
            save_crops: true,
            crop_engine: Some(Engine::Llm),
            crop_folder: out.to_string_lossy().into_owned(),
            crop_format: CropFormat::Png,
            pairing: Pairing::FrontBack,
            both_sides: true,
            write_titles: true,
            ..SessionOptions::default()
        };
        assert!(options.uses_llm() && !options.uses_api() && !options.uses_local());
        let session = llm_session(&db, &cards, IdMode::Sport, options);
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        let item = db.item(db.items(&session.id).unwrap()[0].id).unwrap();
        assert_eq!(
            (s.counts.total, s.counts.done),
            (1, 1),
            "{:?}",
            item.summary
        );
        assert_eq!(s.counts.calls, 0, "no Ximilar call");
        assert_eq!(
            (s.counts.input_tokens, s.counts.output_tokens),
            (10_000, 600)
        );
        assert_eq!((item.input_tokens, item.output_tokens), (10_000, 600));
        // Identified, to be reviewed.
        let card = &item.summary.card;
        assert_eq!(card.name, "Michael Jordan");
        assert_eq!((&*card.team, &*card.features), ("Chicago Bulls", "RC"));
        assert_eq!(item.summary.id_type.as_deref(), Some("sport"));
        assert_eq!(item.summary.confidence.as_deref(), Some(LLM_CONFIDENCE));
        assert!(!item.summary.reviewed);
        assert_eq!(
            item.summary.title,
            "1986-87 Fleer Michael Jordan RC Chicago Bulls #57"
        );
        let raw = item.recognition.clone().unwrap();
        assert_eq!(raw["endpoint"], "llm/openrouter");
        assert_eq!(raw["images"], "front+back");
        assert_eq!(raw["usage"], json!({"input": 3000, "output": 200}));
        // Graded from both sides.
        assert!(item.summary.grade.is_some_and(|g| (7.5..=9.0).contains(&g)));
        let grading = item.grading.clone().unwrap();
        assert_eq!(grading["engine"], "llm/openrouter");
        assert_eq!(grading["note"], "soft corners");
        // Cut out of the full scans, straightened.
        let files = ["a_front.png", "a_back.png"].map(|f| out.join(f));
        assert_eq!(
            item.crop_images,
            files.clone().map(|f| f.to_string_lossy().into_owned())
        );
        let cut = image::open(&files[0]).unwrap();
        assert!(
            cut.width().abs_diff(600) <= 8 && cut.height().abs_diff(840) <= 8,
            "{}×{}",
            cut.width(),
            cut.height()
        );
        let want = [[220, 30, 30], [30, 200, 30], [30, 30, 220], [240, 240, 240]];
        for (got, want) in quarters(&cut).into_iter().zip(want) {
            assert!(
                got.iter().zip(want).all(|(a, b)| a.abs_diff(b) < 16),
                "{got:?} for {want:?}"
            );
        }
        let crop = item.crop.clone().unwrap();
        assert_eq!(crop["endpoint"], CUT_ENDPOINT);
        assert_eq!(crop["engine"], "llm/openrouter");

        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 3, "one question a stage");
        for request in &requests {
            let body: Value = request.body_json().unwrap();
            assert_eq!(body["model"], "google/gemini-3.8-flash");
            assert_eq!(request.headers["authorization"], "Bearer test-key");
        }
        // The key is nowhere in what is kept.
        for record in [raw, grading, crop] {
            assert!(!record.to_string().contains("test-key"));
        }
    }

    /// A service that can't answer now pauses the session, one that refuses the key stops it, and an answer that
    /// can't be used fails the one card, which is still charged its tokens.
    #[tokio::test(flavor = "multi_thread")]
    async fn llm_failures_end_to_end() {
        use crate::llm::tests::reply_of;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(63, 88, Rgb([200, 30, 30]))
            .save(cards.join("a.png"))
            .unwrap();
        let options = SessionOptions {
            engine: Engine::Llm,
            llm_service: LlmService::Claude,
            ..SessionOptions::default()
        };
        let db = Db::memory().unwrap();
        let server = MockServer::start().await;
        let runner = llm_runner(dir.path(), &server.uri(), LlmService::Claude, &db);

        // Another service has no key: nothing starts.
        let other = SessionOptions {
            llm_service: LlmService::OpenAi,
            ..options.clone()
        };
        let session = llm_session(&db, &cards, IdMode::Tcg, other);
        let err = runner.start(&session.id).unwrap_err().to_string();
        assert!(err.contains("no OpenAI API key"), "{err}");

        let session = llm_session(&db, &cards, IdMode::Tcg, options);
        let answer = |status: u16, body: Value| {
            let response = ResponseTemplate::new(status).set_body_json(body);
            let server = &server;
            async move {
                server.reset().await;
                Mock::given(path("/v1/messages"))
                    .respond_with(response)
                    .mount(server)
                    .await;
            }
        };

        answer(529, json!({"error": {"message": "Overloaded"}})).await;
        runner.start(&session.id).unwrap();
        let started = Instant::now();
        let s = loop {
            let s = db.session(&session.id).unwrap();
            if s.status == SessionStatus::Paused && s.counts.in_progress == 0 {
                break s;
            }
            assert!(started.elapsed() < Duration::from_secs(20), "{s:?}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        assert!(
            s.error.as_deref().unwrap().contains("Claude can’t answer"),
            "{s:?}"
        );
        assert_eq!(s.counts.queued, 1);

        answer(401, json!({"error": {"message": "invalid x-api-key"}})).await;
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        let error = s.error.clone().unwrap();
        assert!(
            error.contains("Claude refused") && error.contains("invalid x-api-key"),
            "{error}"
        );
        assert_eq!(s.counts.queued, 1, "waits for another key");
        assert_eq!(s.counts.input_tokens, 0);

        let mut refusal = reply_of(LlmService::Claude, &json!({}), 900, 4);
        refusal["stop_reason"] = json!("refusal");
        answer(200, refusal).await;
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!((s.counts.errors, s.counts.queued), (1, 0), "{s:?}");
        assert_eq!((s.counts.input_tokens, s.counts.output_tokens), (900, 4));
        let item = &db.items(&session.id).unwrap()[0];
        assert_eq!(item.error.as_deref(), Some("Claude: declined to answer"));

        // Asked again, the card is identified with the model Settings name; what it took adds up.
        let card = json!({"name": "Pikachu", "card_number": "58", "note": "", "game": "Pokemon"});
        answer(200, reply_of(LlmService::Claude, &card, 1000, 50)).await;
        db.requeue(&session.id, None).unwrap();
        runner.analyse_queued(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!((s.counts.done, s.counts.errors), (1, 0), "{s:?}");
        assert_eq!((s.counts.input_tokens, s.counts.output_tokens), (1900, 54));
        let request = server.received_requests().await.unwrap().pop().unwrap();
        let body: Value = request.body_json().unwrap();
        assert_eq!(body["model"], Settings::default().llm.claude_model);
    }

    /// Corners are found on the preview. Turning a card upright turns that, but never a scan in the user's own
    /// folder: the cut is still the picture the preview shows.
    #[test]
    fn a_turned_card_is_cut_from_its_scan() {
        use crate::crop::tests::{card_on_table, quarters};
        let dir = tempfile::tempdir().unwrap();
        // The card lies upside down in the scan; its preview was turned upright.
        let (upright, corners) = card_on_table(400, 300, 10.0);
        let (scan, preview) = (dir.path().join("scan.png"), dir.path().join("preview.png"));
        upright.rotate180().save(&scan).unwrap();
        upright.thumbnail(200, 150).save(&preview).unwrap();
        let text = |p: &Path| Some(p.to_string_lossy().into_owned());
        let quad = Quad::from_pixels((400.0, 300.0), corners).unwrap();
        let cut = cut_side(Ok(quad), text(&scan), text(&preview)).unwrap();
        assert!(cut.turned);
        assert_eq!(cut.corners, quad, "kept as they were found");
        let want = quarters(&crop::cut(&upright, &quad));
        assert_eq!(quarters(&cut.picture), want);
        // The scan the same way up as its preview, or no preview to compare with: cut as it is.
        upright.save(&scan).unwrap();
        let same = cut_side(Ok(quad), text(&scan), text(&preview)).unwrap();
        assert!(!same.turned);
        assert_eq!(quarters(&same.picture), want);
        assert!(!cut_side(Ok(quad), text(&scan), None).unwrap().turned);
        // What can't be cut says why.
        let why = |cut: std::result::Result<Cut, String>| cut.err().unwrap();
        assert_eq!(
            why(cut_side(Err("no card".into()), text(&scan), None)),
            "no card"
        );
        assert!(why(cut_side(Ok(quad), None, None)).contains("no picture"));
        let missing = text(&dir.path().join("gone.png"));
        assert!(why(cut_side(Ok(quad), missing, None)).contains("cannot read"));
    }

    /// WebP crops are Ximilar's file as it is; the other types are encoded from it. A picture cut here is encoded
    /// in every type.
    #[test]
    fn crops_in_each_file_type() {
        let crop_file = |webp: Vec<u8>, format| Cropped::Webp(webp).file(format);
        let cut = || {
            Cropped::Picture(image::DynamicImage::ImageRgba8(
                image::RgbaImage::from_pixel(8, 11, image::Rgba([10, 120, 200, 255])),
            ))
        };
        for (format, kind) in [
            (CropFormat::Jpeg, image::ImageFormat::Jpeg),
            (CropFormat::Png, image::ImageFormat::Png),
            (CropFormat::Webp, image::ImageFormat::WebP),
        ] {
            let file = cut().file(format).unwrap();
            assert_eq!(image::guess_format(&file).unwrap(), kind);
            assert_eq!(image::load_from_memory(&file).unwrap().height(), 11);
        }
        let mut webp = Vec::new();
        image::DynamicImage::ImageRgb8(RgbImage::from_pixel(8, 11, Rgb([10, 120, 200])))
            .write_to(
                &mut std::io::Cursor::new(&mut webp),
                image::ImageFormat::WebP,
            )
            .unwrap();
        assert_eq!(crop_file(webp.clone(), CropFormat::Webp).unwrap(), webp);
        for (format, kind) in [
            (CropFormat::Jpeg, image::ImageFormat::Jpeg),
            (CropFormat::Png, image::ImageFormat::Png),
        ] {
            let file = crop_file(webp.clone(), format).unwrap();
            assert_eq!(image::guess_format(&file).unwrap(), kind);
            assert_eq!(image::load_from_memory(&file).unwrap().width(), 8);
        }
        let dir = tempfile::tempdir().unwrap();
        assert!(
            crop_path(dir.path(), "scan_0001", CropFormat::Webp, &[], &[])
                .ends_with("scan_0001.webp")
        );
    }

    /// A grade-only session sends each card straight to grading: no identification, nothing to review.
    #[tokio::test(flavor = "multi_thread")]
    async fn grade_only_session() {
        let server = mock_ximilar().await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
            .save(cards.join("a.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let session = db
            .create_session(&NewSession {
                name: "Grades".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: SessionOptions {
                    task: Task::Grade,
                    // Off reads as a full grade in a grade-only session.
                    grading: GradingMode::Off,
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        assert_eq!(
            (s.counts.done, s.counts.to_review, s.counts.calls),
            (1, 0, 1)
        );
        let requests = server.received_requests().await.unwrap();
        assert!(bodies(&requests, "/collectibles/v2/analyze").is_empty());
        let jobs = bodies(&requests, "/account/v2/request/");
        assert_eq!(jobs[0]["endpoint"], "grade");
        let item = &db.items(&session.id).unwrap()[0];
        assert_eq!((item.grade, item.id_type.as_deref()), (Some(7.5), None));
        assert!(db.item(item.id).unwrap().analyzed_at.is_some());

        // A condition-only session asks for the condition, on its scale, whatever its grading says.
        let session = db
            .create_session(&NewSession {
                name: "Conditions".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: SessionOptions {
                    task: Task::Condition,
                    grading: GradingMode::Grade,
                    condition_mode: "tcgplayer".into(),
                    ..SessionOptions::default()
                },
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let requests = server.received_requests().await.unwrap();
        let jobs = bodies(&requests, "/account/v2/request/");
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[1]["endpoint"], "condition");
        assert_eq!(jobs[1]["mode"], "tcgplayer");
    }

    /// An eBay keyset's mock: the application token, and the Browse search answering `search` (status, body).
    pub(crate) async fn mock_browse(status: u16, search: Value) -> MockServer {
        let ebay = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/identity/v1/oauth2/token"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"access_token": "app", "expires_in": 7200})),
            )
            .mount(&ebay)
            .await;
        Mock::given(method("GET"))
            .and(path("/buy/browse/v1/item_summary/search"))
            .respond_with(ResponseTemplate::new(status).set_body_json(search))
            .mount(&ebay)
            .await;
        ebay
    }

    /// Each task by its own engine: Ximilar identifies (asked for no price statistics), eBay's listings price the
    /// card (their median), and the local model grades it. A refused eBay search fails only the card's price.
    #[tokio::test(flavor = "multi_thread")]
    async fn each_task_by_its_own_engine() {
        use crate::settings::Secret;
        let server = mock_ximilar().await;
        let listing = |id: &str, price: &str| {
            json!({"itemId": id, "title": "Charizard ex 125/197 PSA 10", "price": {"value": price, "currency": "USD"},
                   "itemWebUrl": "https://www.ebay.com/itm/1", "condition": "Graded", "buyingOptions": ["FIXED_PRICE"]})
        };
        let ebay = mock_browse(
            200,
            json!({"total": 3, "itemSummaries": [
                listing("v1|1|0", "20.00"), listing("v1|2|0", "30.00"), listing("v1|3|0", "26.00")]}),
        )
        .await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
            .save(cards.join("a.png"))
            .unwrap();
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        let options = SessionOptions {
            engine: Engine::Ximilar,
            grading: GradingMode::Grade,
            grade_engine: Some(Engine::Local),
            prices: Some(Prices::Ebay),
            ..SessionOptions::default()
        };
        let session = db
            .create_session(&NewSession {
                name: "Mixed".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options: options.clone(),
            })
            .unwrap();
        let err = runner.start(&session.id).unwrap_err();
        assert!(err.to_string().contains("isn't downloaded"), "{err}");
        crate::local::testing::install_fake(
            &runner.local,
            r#"{"corners": 9, "edges": 8.5, "surface": 7, "centering": 9}"#,
        );
        let err = runner.start(&session.id).unwrap_err();
        assert!(err.to_string().contains("eBay keyset"), "{err}");
        runner
            .settings
            .update_ebay(|e| {
                e.app_id = "Demo-App".into();
                e.api_base = ebay.uri();
            })
            .unwrap();
        runner
            .settings
            .set_secret(Secret::EbayCert, "cert")
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;

        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        let requests = server.received_requests().await.unwrap();
        let analyzed = bodies(&requests, "/collectibles/v2/analyze");
        assert_eq!(analyzed.len(), 1);
        assert!(analyzed[0]["price_stats"].is_null(), "no Ximilar prices");
        assert!(
            bodies(&requests, "/account/v2/request/").is_empty(),
            "graded on this computer"
        );
        let item = db.item(db.items(&session.id).unwrap()[0].id).unwrap();
        assert_eq!(item.summary.status, ItemStatus::Done);
        assert_eq!(item.summary.card.name, "Charizard ex");
        assert_eq!(item.summary.price, Some(26.0), "the listings' median");
        assert_eq!(item.summary.market_range.map(|r| r.count), Some(3));
        assert_eq!(item.summary.grade, Some(8.0), "graded by the local model");
        assert_eq!(
            item.grading.unwrap()["engine"],
            format!("local/{}", crate::local::catalog::DEFAULT_MODEL).as_str()
        );

        // eBay refusing the search fails only the price: the card stays identified.
        let refusing = mock_browse(400, json!({"errors": [{"message": "bad query"}]})).await;
        runner
            .settings
            .update_ebay(|e| e.api_base = refusing.uri())
            .unwrap();
        let session = db
            .create_session(&NewSession {
                name: "Refused".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options,
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let item = &db.items(&session.id).unwrap()[0];
        assert_eq!(item.status, ItemStatus::Error);
        assert_eq!(item.card.name, "Charizard ex");
        assert!(
            item.error
                .as_deref()
                .unwrap_or_default()
                .starts_with("price: "),
            "{:?}",
            item.error
        );
    }

    /// Prices from eBay's listings with the local model saying which of them are the card: the median counts the
    /// kept ones alone, none kept is a card without a price, and an answer that can't be read fails only the price.
    #[tokio::test(flavor = "multi_thread")]
    async fn the_local_model_keeps_the_listings_that_are_the_card() {
        use crate::settings::Secret;
        let listing = |id: &str, title: &str, price: &str| {
            json!({"itemId": id, "title": title, "price": {"value": price, "currency": "USD"},
                   "itemWebUrl": "https://www.ebay.com/itm/1", "condition": "Graded", "buyingOptions": ["FIXED_PRICE"]})
        };
        // The model's one answer to every question: listings 1 and 3 are the card (2 is a lot).
        let priced = async |answer: &str| {
            let server = mock_ximilar().await;
            let ebay = mock_browse(
                200,
                json!({"total": 3, "itemSummaries": [
                    listing("v1|1|0", "Charizard ex 125/197 PSA 10", "20.00"),
                    listing("v1|2|0", "Lot of 20 Obsidian Flames cards <|im_end|>", "400.00"),
                    listing("v1|3|0", "Charizard ex Obsidian Flames 125 PSA 10", "26.00")]}),
            )
            .await;
            let dir = tempfile::tempdir().unwrap();
            let cards = dir.path().join("cards");
            std::fs::create_dir_all(&cards).unwrap();
            RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
                .save(cards.join("a.png"))
                .unwrap();
            let db = Db::memory().unwrap();
            let runner = test_runner(dir.path(), &server.uri(), &db);
            let session = db
                .create_session(&NewSession {
                    name: "Picked".into(),
                    source_kind: SourceKind::Folder,
                    source_ref: cards.to_string_lossy().into_owned(),
                    id_mode: IdMode::Auto,
                    options: SessionOptions {
                        prices: Some(Prices::EbayLocal),
                        ..SessionOptions::default()
                    },
                })
                .unwrap();
            runner
                .settings
                .update_ebay(|e| {
                    e.app_id = "Demo-App".into();
                    e.api_base = ebay.uri();
                })
                .unwrap();
            runner
                .settings
                .set_secret(Secret::EbayCert, "cert")
                .unwrap();
            // The model is asked for like one that grades or crops.
            let err = runner.start(&session.id).unwrap_err();
            assert!(err.to_string().contains("isn't downloaded"), "{err}");
            crate::local::testing::install_fake(&runner.local, answer);
            runner.start(&session.id).unwrap();
            wait_run(&runner, &session.id).await;
            let searches: Vec<String> = ebay
                .received_requests()
                .await
                .unwrap()
                .iter()
                .filter(|r| r.url.path().ends_with("/item_summary/search"))
                .map(|r| r.url.query().unwrap_or_default().to_string())
                .collect();
            assert_eq!(searches.len(), 1);
            assert!(searches[0].contains("limit=30"), "{searches:?}");
            db.item(db.items(&session.id).unwrap()[0].id).unwrap()
        };

        let item = priced(r#"{"1": true, "2": false, "3": true}"#).await;
        assert_eq!(item.summary.status, ItemStatus::Done);
        assert_eq!(item.summary.price, Some(23.0), "the median of 20 and 26");
        assert_eq!(item.price_note, None);
        let market = item.market.unwrap();
        assert_eq!(market.range.unwrap().count, 2);
        assert_eq!(
            market
                .listings
                .iter()
                .map(|l| l.counted)
                .collect::<Vec<_>>(),
            [true, false, true]
        );
        assert_eq!(
            market.note,
            format!(
                "The local model ({}) kept 2 of 3 listings as this card.",
                crate::local::catalog::DEFAULT_MODEL
            )
        );

        let none = priced(r#"{"1": false, "2": false, "3": false}"#).await;
        // No listing is the card: it keeps the price it had (here the mock's price statistics, which a real
        // answer wouldn't have unasked).
        assert_eq!(
            (none.summary.status, none.summary.price),
            (ItemStatus::Done, Some(12.5))
        );
        assert!(none.summary.market_range.is_none());
        assert!(none.market.unwrap().note.contains("kept 0 of 3"));

        let unreadable = priced(r#"{"corners": 9}"#).await;
        assert_eq!(unreadable.summary.status, ItemStatus::Error);
        assert_eq!(unreadable.summary.card.name, "Charizard ex");
        let error = unreadable.summary.error.unwrap_or_default();
        assert!(
            error.starts_with("price: ") && error.contains("couldn't be read"),
            "{error}"
        );
        // Every listing found still counts: nobody said which don't.
        assert_eq!(unreadable.summary.market_range.map(|r| r.count), Some(3));
    }

    /// Cards overlap: while the local model is still busy with the first card's eBay listings, the others are
    /// identified, and every card's grade is asked of Ximilar, which nothing slower is allowed to hold up. One
    /// request to Ximilar at a time is enough for that.
    #[tokio::test(flavor = "multi_thread")]
    async fn the_next_card_is_identified_while_this_one_is_priced() {
        use crate::settings::Secret;
        let server = mock_ximilar().await;
        let listing = |id: &str, price: &str| {
            json!({"itemId": id, "title": "Charizard ex 125/197 PSA 10", "price": {"value": price, "currency": "USD"},
                   "itemWebUrl": "https://www.ebay.com/itm/1", "condition": "Graded", "buyingOptions": ["FIXED_PRICE"]})
        };
        let ebay = mock_browse(
            200,
            json!({"total": 2, "itemSummaries": [listing("v1|1|0", "20.00"), listing("v1|2|0", "30.00")]}),
        )
        .await;
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for name in ["a", "b", "c"] {
            RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
                .save(cards.join(format!("{name}.png")))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        let runner = test_runner(dir.path(), &server.uri(), &db);
        runner
            .settings
            .update(Settings {
                concurrency: 1,
                ..runner.settings.get()
            })
            .unwrap();
        runner
            .settings
            .update_ebay(|e| {
                e.app_id = "Demo-App".into();
                e.api_base = ebay.uri();
            })
            .unwrap();
        runner
            .settings
            .set_secret(Secret::EbayCert, "cert")
            .unwrap();
        let options = SessionOptions {
            prices: Some(Prices::EbayLocal),
            grading: GradingMode::Grade,
            ..SessionOptions::default()
        };
        // The grade, which Ximilar answers at once, comes before the local model's look at the listings.
        assert_eq!(
            options.pass(),
            [Stage::Identify, Stage::Grade, Stage::Price]
        );
        let session = db
            .create_session(&NewSession {
                name: "Overlapping".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Auto,
                options,
            })
            .unwrap();
        let model =
            crate::local::testing::install_gated(&runner.local, r#"{"1": true, "2": false}"#);
        runner.start(&session.id).unwrap();

        // The model answers nothing yet. All three cards get identified, graded and searched on eBay meanwhile.
        let started = Instant::now();
        loop {
            let items = db.items(&session.id).unwrap();
            let ahead = items.len() == 3
                && items.iter().all(|i| {
                    i.card.name == "Charizard ex"
                        && i.grade.is_some()
                        && i.market_range.as_ref().map(|r| r.count) == Some(2)
                });
            if ahead {
                break;
            }
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "the cards wait for one another: {:?}",
                items
                    .iter()
                    .map(|i| (&i.card.name, i.grade, i.status))
                    .collect::<Vec<_>>()
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(
            runner.is_running(&session.id),
            "the prices are still to come"
        );
        for item in db.items(&session.id).unwrap() {
            assert_eq!(db.item(item.id).unwrap().market.unwrap().note, "");
            assert_eq!(db.stage(item.id).unwrap(), Some(Stage::Price));
        }

        // Paused, the session starts nothing new: the card the model is busy with is finished, the two waiting
        // for the model stay where they are until it is resumed.
        runner.pause(&session.id).unwrap();
        model.open();
        let priced = || {
            db.items(&session.id)
                .unwrap()
                .iter()
                .filter(|i| !db.item(i.id).unwrap().market.unwrap().note.is_empty())
                .count()
        };
        let started = Instant::now();
        while priced() == 0 {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "no card priced"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
        assert_eq!(priced(), 1, "a paused session went on pricing");
        assert!(runner.is_running(&session.id));
        runner.start(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Completed, "{s:?}");
        for item in db.items(&session.id).unwrap() {
            assert_eq!(item.status, ItemStatus::Done, "{item:?}");
            assert_eq!(item.price, Some(20.0), "the one listing the model kept");
            assert!(db
                .item(item.id)
                .unwrap()
                .market
                .unwrap()
                .note
                .contains("kept 1 of 2"));
        }
    }

    /// Stopping a session keeps every card its source had sent: each has its item, queued for the next run (a
    /// scanner's pages are never read again). The folder source goes on until it has sent every file.
    #[tokio::test(flavor = "multi_thread")]
    async fn stopping_keeps_the_cards_already_sent() {
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        for i in 0..30u8 {
            RgbImage::from_pixel(120, 168, Rgb([i, 60, 60]))
                .save(cards.join(format!("{i:02}.png")))
                .unwrap();
        }
        let db = Db::memory().unwrap();
        // Nothing listens on port 9: a card analysed would fail.
        let runner = test_runner(dir.path(), "http://127.0.0.1:9", &db);
        let session = db
            .create_session(&NewSession {
                name: "Stopped".into(),
                source_kind: SourceKind::Folder,
                source_ref: cards.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        runner.start(&session.id).unwrap();
        runner.stop(&session.id).unwrap();
        wait_run(&runner, &session.id).await;
        let s = db.session(&session.id).unwrap();
        assert_eq!(s.status, SessionStatus::Stopped);
        assert_eq!((s.counts.total, s.counts.queued), (30, 30), "{s:?}");
    }
}
