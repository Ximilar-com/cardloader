//! Everything the UI can call. Errors reach the UI as strings.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, State};

use crate::backup;
use crate::chat::{ChatSummary, ChatView, Chats};
use crate::db::Db;
use crate::ebay::listing::{self as ebay_listing, CardCondition};
use crate::ebay::sites::site_of;
use crate::ebay::sync::{DraftItem, EbayProgress, Job};
use crate::ebay::title;
use crate::ebay::{self, EbaySetup};
use crate::error::{Error, Result};
use crate::export;
use crate::llm::{LlmClient, LlmModel};
use crate::local::compare::{self, CompareReport, CompareRow};
use crate::local::{self, ModelStatus};
use crate::market::{self, shopify, tcgplayer, whatnot, Format, PricedItem};
use crate::mcp::claude_desktop::{self, ClaudeDesktop};
use crate::mcp::{McpServer, McpStatus};
use crate::model::*;
use crate::runner::{Runner, LLM_CONFIDENCE};
use crate::settings::{Secret, Settings, SettingsStore, SettingsView};
use crate::source::csv_file::{self, CsvPreview};
use crate::source::{self, scanner};
use crate::update::{UpdateInfo, Updates};
use crate::ximilar::cards_cloud::{CardsCloudApi, MAX_SESSION_NAME};
use tokio_util::sync::CancellationToken;

/// The app's state. Tauri commands and the MCP server both work through it; the operations with more to them
/// than one `Db` or `Runner` call are its methods, so both do them alike.
#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub settings: Arc<SettingsStore>,
    pub runner: Arc<Runner>,
}

type S<'a> = State<'a, AppState>;

// ---- settings ------------------------------------------------------------------------------------

#[tauri::command]
pub fn get_settings(state: S) -> SettingsView {
    state.settings.view()
}

/// Gives every window the look the settings ask for (light, dark, or the computer's).
pub fn show_theme(app: &AppHandle, theme: &str) {
    use tauri::Manager;
    let theme = crate::settings::window_theme(theme);
    for window in app.webview_windows().values() {
        let _ = window.set_theme(theme);
    }
}

/// Saves the settings; the MCP server starts, stops or moves as they say.
#[tauri::command]
pub async fn save_settings(
    app: AppHandle,
    state: S<'_>,
    mcp: State<'_, Arc<McpServer>>,
    settings: Settings,
) -> Result<SettingsView> {
    let device = local::Device::from_setting(&settings.local_device);
    show_theme(&app, &settings.theme);
    state.settings.update(settings)?;
    state.runner.local.set_device(device);
    mcp.apply().await;
    Ok(state.settings.view())
}

/// Whether the MCP server runs, where, and the token agents send.
#[tauri::command]
pub async fn mcp_status(mcp: State<'_, Arc<McpServer>>) -> Result<McpStatus> {
    Ok(mcp.status().await)
}

/// Whether Claude Desktop is installed here and already starts Cardloader.
#[tauri::command]
pub fn claude_desktop_status() -> Result<ClaudeDesktop> {
    Ok(claude_desktop::status(
        &claude_desktop::candidates(),
        &this_program()?,
    ))
}

/// Adds Cardloader to Claude Desktop's MCP servers: Claude starts it the next time it opens.
#[tauri::command]
pub fn add_to_claude_desktop() -> Result<ClaudeDesktop> {
    claude_desktop::add(&claude_desktop::candidates(), &this_program()?)
}

fn this_program() -> Result<String> {
    Ok(std::env::current_exe()?.to_string_lossy().into_owned())
}

/// A new token for agents; the old one stops working.
#[tauri::command]
pub async fn regenerate_mcp_token(mcp: State<'_, Arc<McpServer>>) -> Result<McpStatus> {
    mcp.regenerate_token()?;
    Ok(mcp.status().await)
}

#[tauri::command]
pub fn set_token(state: S, token: String) -> Result<SettingsView> {
    state.settings.set_token(&token)?;
    Ok(state.settings.view())
}

/// Stores the user's API key of an LLM service; empty clears it.
#[tauri::command]
pub fn set_llm_key(state: S, service: LlmService, key: String) -> Result<SettingsView> {
    state.settings.set_secret(Secret::LlmKey(service), &key)?;
    Ok(state.settings.view())
}

/// The models of an LLM service that can identify, grade and crop cards; fails when the service refuses the key.
#[tauri::command]
pub async fn llm_models(state: S<'_>, service: LlmService) -> Result<Vec<LlmModel>> {
    state.llm_models(service).await
}

impl AppState {
    pub async fn llm_models(&self, service: LlmService) -> Result<Vec<LlmModel>> {
        let key = self.settings.secret(Secret::LlmKey(service));
        let base = self.settings.get().llm.api_base;
        let client = LlmClient::new(service, "", &key.unwrap_or_default(), &base)?;
        Ok(client.models().await?)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionCheck {
    pub ok: bool,
    pub account: Option<String>,
    pub error: Option<String>,
    pub cards_cloud: bool,
    pub cards_cloud_error: Option<String>,
}

#[tauri::command]
pub async fn test_connection(state: S<'_>) -> Result<ConnectionCheck> {
    state.connection().await
}

impl AppState {
    pub async fn connection(&self) -> Result<ConnectionCheck> {
        let client = self.runner.client()?;
        let account = client
            .request(Method::GET, "account/v2/details/", &[], None)
            .await;
        let cards_cloud = CardsCloudApi::new(client).ping().await;
        Ok(ConnectionCheck {
            ok: account.is_ok(),
            account: account.as_ref().ok().map(|a| {
                a["email"]
                    .as_str()
                    .or(a["username"].as_str())
                    .unwrap_or("authenticated")
                    .to_string()
            }),
            error: account.err().map(|e| e.to_string()),
            cards_cloud: cards_cloud.is_ok(),
            cards_cloud_error: cards_cloud.err().map(|e| e.to_string()),
        })
    }
}

// ---- sessions ------------------------------------------------------------------------------------

#[tauri::command]
pub fn list_sessions(state: S) -> Result<Vec<Session>> {
    state.db.sessions()
}

/// Cards analysed per day over the last `days` days (today included), for the dashboard.
#[tauri::command]
pub fn dashboard_activity(state: S, days: u32) -> Result<Vec<DayCount>> {
    use chrono::{Duration, Local, SecondsFormat, TimeZone, Utc};
    let first = Local::now().date_naive() - Duration::days(i64::from(days.max(1)) - 1);
    let since = Local
        .from_local_datetime(&first.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map(|t| t.with_timezone(&Utc))
        .unwrap_or_else(Utc::now);
    state
        .db
        .analysed_per_day(&since.to_rfc3339_opts(SecondsFormat::Millis, true))
}

#[tauri::command]
pub fn get_session(state: S, id: String) -> Result<Session> {
    state.db.session(&id)
}

/// `remote_session`: the ID (or link) of a Cards Cloud session to continue — the new session syncs into it and
/// skips the files whose cards it has.
#[tauri::command]
pub async fn create_session(
    state: S<'_>,
    session: NewSession,
    remote_session: Option<String>,
) -> Result<Session> {
    state.create_session(session, remote_session).await
}

impl AppState {
    pub async fn create_session(
        &self,
        mut session: NewSession,
        remote_session: Option<String>,
    ) -> Result<Session> {
        if session.name.trim().is_empty() {
            return Err(Error::msg("the session needs a name"));
        }
        if session.source_ref.trim().is_empty() {
            return Err(Error::msg(match session.source_kind {
                SourceKind::Scanner => "pick a scanner",
                _ => "pick a folder",
            }));
        }
        valid_options(&session.options)?;
        valid_crop_folder(&session.options, session.source_kind, &session.source_ref)?;
        let remote = match remote_session.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(text) => {
                let id = remote_session_id(text).ok_or_else(|| {
                    Error::msg(
                        "the Cards Cloud session ID looks like 1b4e28ba-2fa1-11d2-883f-0016d3cca427",
                    )
                })?;
                match self.cards_cloud()?.get(&id).await {
                    Ok(_) => Some(id),
                    Err(e) if e.status() == Some(404) => {
                        return Err(Error::msg(
                            "no Cards Cloud session has this ID (check the workspace in Settings)",
                        ))
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        };
        if remote.is_some() {
            session.options.sync_remote = true;
        }
        let created = self.db.create_session(&session)?;
        if remote.is_some() {
            self.db.set_remote(&created.id, remote.as_deref(), None)?;
        }
        // Sessions an agent creates show up in the open app too.
        self.runner.emit_session(&created.id);
        self.db.session(&created.id)
    }
}

/// The session ID in what was pasted: the ID itself or a link to the session.
fn remote_session_id(text: &str) -> Option<String> {
    text.split(|c: char| !(c.is_ascii_hexdigit() || c == '-'))
        .filter_map(|part| uuid::Uuid::try_parse(part).ok())
        .next_back()
        .map(|id| id.hyphenated().to_string())
}

fn valid_options(options: &SessionOptions) -> Result<()> {
    let custom = options.custom_endpoint.trim();
    if !custom.is_empty() && crate::ximilar::recognition::custom_path(custom).is_none() {
        return Err(Error::msg(
            "the custom endpoint is a path such as collectibles/v2/your_endpoint",
        ));
    }
    use crate::ximilar::recognition::{SPORTS, TCG_GAMES};
    let sub = options.subcategory.as_str();
    if !sub.is_empty() && !TCG_GAMES.contains(&sub) && !SPORTS.contains(&sub) {
        return Err(Error::msg(format!("unknown game or sport: {sub}")));
    }
    let alphabets = crate::ximilar::recognition::ALPHABETS;
    if !options.alphabet.is_empty() && !alphabets.contains(&options.alphabet.as_str()) {
        return Err(Error::msg(format!(
            "the alphabet is one of {}",
            alphabets.join(", ")
        )));
    }
    Ok(())
}

/// A crop session's folder is a folder of its own: crops written into the folder being read (or watched) would
/// come back as new cards.
fn valid_crop_folder(options: &SessionOptions, source: SourceKind, source_ref: &str) -> Result<()> {
    let folder = options.crop_folder.trim();
    if !options.crops() || folder.is_empty() {
        return Ok(());
    }
    let folder = Path::new(folder);
    if !folder.is_absolute() {
        return Err(Error::msg("give the crop folder's full path"));
    }
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    if matches!(source, SourceKind::Folder | SourceKind::WatchFolder)
        && real(folder) == real(Path::new(source_ref))
    {
        return Err(Error::msg(
            "the crops can't go into the folder the cards are read from; choose another folder",
        ));
    }
    Ok(())
}

/// Cards that were identified and cards that never were can't share a session: review, selling and Cards Cloud go
/// by what the session does. Until it has cards, a session can become anything.
fn keeps_its_kind(before: &Session, options: &SessionOptions) -> Result<()> {
    if before.counts.total > 0 && before.options.identifies() != options.identifies() {
        return Err(Error::msg(
            "the session already has cards: make a new session to identify them, or to only grade or crop them",
        ));
    }
    Ok(())
}

fn valid_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::msg("the session needs a name"));
    }
    if name.chars().count() > MAX_SESSION_NAME {
        return Err(Error::msg(format!(
            "the name is too long (at most {MAX_SESSION_NAME} characters)"
        )));
    }
    Ok(name)
}

/// Changes a session's settings; they apply to the cards analysed from then on.
#[tauri::command]
pub fn update_session(
    state: S,
    id: String,
    name: String,
    id_mode: IdMode,
    options: SessionOptions,
) -> Result<Session> {
    if state.runner.is_running(&id) {
        return Err(Error::msg("stop the session before changing its settings"));
    }
    let before = state.db.session(&id)?;
    let name = valid_name(&name)?;
    valid_options(&options)?;
    valid_crop_folder(&options, before.source_kind, &before.source_ref)?;
    keeps_its_kind(&before, &options)?;
    state.db.update_session_meta(&id, name, id_mode, &options)?;
    if before.name != name {
        state.runner.push_remote_name(&id);
    }
    state.runner.emit_session(&id);
    state.db.session(&id)
}

/// Renames a session (also while it runs) and its Cards Cloud copy.
#[tauri::command]
pub fn rename_session(state: S, id: String, name: String) -> Result<Session> {
    let name = valid_name(&name)?;
    state.db.rename_session(&id, name)?;
    state.runner.push_remote_name(&id);
    state.runner.emit_session(&id);
    state.db.session(&id)
}

/// Deletes a session with the files cardloader made for it (never the user's originals), and optionally
/// its Cards Cloud copy — first, so a failure there keeps the local session.
#[tauri::command]
pub async fn delete_session(state: S<'_>, id: String, delete_remote: Option<bool>) -> Result<()> {
    state
        .delete_session(&id, delete_remote.unwrap_or(false))
        .await
}

impl AppState {
    pub async fn delete_session(&self, id: &str, delete_remote: bool) -> Result<()> {
        let session = self.db.session(id)?;
        self.runner.stop(id)?;
        self.runner.wait_idle(id).await;
        if let (true, Some(remote)) = (delete_remote, &session.remote_session_id) {
            match self.cards_cloud()?.delete(remote).await {
                Err(e) if e.status() != Some(404) => {
                    return Err(Error::msg(format!(
                        "could not delete the Cards Cloud copy, nothing was deleted: {e}"
                    )))
                }
                _ => {
                    self.db.unlink_remote(remote)?;
                }
            }
        }
        self.db.delete_session(id)?;
        let dir = self.runner.session_dir(id);
        if dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        self.runner.emit_session_deleted(id);
        Ok(())
    }
}

/// Where a session's images are: the folder, or for scanner sessions the scans cardloader saved.
#[tauri::command]
pub fn session_folder(state: S, id: String) -> Result<String> {
    let session = state.db.session(&id)?;
    Ok(match session.source_kind {
        SourceKind::Csv => std::path::Path::new(&session.source_ref)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        SourceKind::Scanner => state
            .runner
            .session_dir(&id)
            .join("scans")
            .to_string_lossy()
            .into_owned(),
        _ => session.source_ref,
    })
}

/// Searches eBay for the card's active listings (and their price range) and keeps them on the card: on
/// `marketplace` (EBAY_DE, …), else on Settings' search site.
#[tauri::command]
pub async fn find_ebay_listings(
    state: S<'_>,
    item_id: i64,
    query: Option<String>,
    marketplace: Option<String>,
) -> Result<ItemDetail> {
    state
        .find_ebay_listings(item_id, query, false, None, marketplace)
        .await?;
    state.db.item(item_id)
}

/// Only these listings of the card's last search are the card, says the user: the range counts them alone.
#[tauri::command]
pub fn keep_ebay_listings(state: S, item_id: i64, listing_ids: Vec<String>) -> Result<ItemDetail> {
    state.keep_ebay_listings(item_id, &listing_ids, "")?;
    state.db.item(item_id)
}

impl AppState {
    /// Searches eBay for an identified card's active listings, by its fields or `query`, and keeps them and their
    /// price range on the card (as a session's eBay price stage does).
    pub async fn find_ebay_listings(
        &self,
        item_id: i64,
        query: Option<String>,
        auctions: bool,
        limit: Option<u32>,
        marketplace: Option<String>,
    ) -> Result<EbayMarket> {
        self.runner
            .find_ebay_listings(item_id, query, auctions, limit, marketplace)
            .await
    }

    /// Only these listings of the card's last search are the card: the range counts them alone. `note` is the
    /// agent's reason; the user's choice has none, and takes an agent's away.
    pub fn keep_ebay_listings(
        &self,
        item_id: i64,
        ids: &[String],
        note: &str,
    ) -> Result<EbayMarket> {
        self.runner.keep_ebay_listings(item_id, ids, note)
    }
}

/// Where a crop session's pictures are (made if there are none yet, so it can be opened).
#[tauri::command]
pub fn crops_folder(state: S, id: String) -> Result<String> {
    let session = state.db.session(&id)?;
    let dir = state.runner.crop_dir(&session);
    std::fs::create_dir_all(&dir)?;
    Ok(dir.to_string_lossy().into_owned())
}

/// What importing this CSV would bring in.
#[tauri::command]
pub async fn preview_csv(path: String) -> Result<CsvPreview> {
    tokio::task::spawn_blocking(move || csv_file::preview(std::path::Path::new(&path)))
        .await
        .map_err(|e| Error::msg(e.to_string()))?
}

/// A new session from a CSV: identified rows become done cards right away; rows with only an image (and,
/// with `reanalyze`, identified rows with an image) are analysed when the session runs.
#[tauri::command]
pub async fn import_csv(state: S<'_>, session: NewSession, reanalyze: bool) -> Result<Session> {
    state.import_csv(session, reanalyze).await
}

impl AppState {
    pub async fn import_csv(&self, session: NewSession, reanalyze: bool) -> Result<Session> {
        valid_name(&session.name)?;
        if session.source_kind != SourceKind::Csv {
            return Err(Error::msg("not a CSV session"));
        }
        let path = std::path::PathBuf::from(&session.source_ref);
        let file = tokio::task::spawn_blocking(move || csv_file::read(&path))
            .await
            .map_err(|e| Error::msg(e.to_string()))??;
        if file.rows.is_empty() {
            return Err(Error::msg("the CSV has no cards or images"));
        }
        let created = self.db.create_session(&session)?;
        if let Err(e) = self
            .runner
            .import_rows(&created.id, file.rows, reanalyze)
            .await
        {
            let _ = self.db.delete_session(&created.id);
            return Err(e);
        }
        let imported = self.db.session(&created.id)?;
        // Nothing left to analyse: the session is complete as imported.
        if imported.counts.total > 0 && !reanalyze && !has_images_to_analyse(&session.source_ref)? {
            self.db
                .set_session_status(&imported.id, SessionStatus::Completed, None)?;
        }
        self.runner.emit_session(&imported.id);
        self.db.session(&imported.id)
    }
}

fn has_images_to_analyse(path: &str) -> Result<bool> {
    Ok(csv_file::read(std::path::Path::new(path))?
        .rows
        .iter()
        .any(|r| !r.has_card() && r.front.is_some()))
}

/// Writes the session's cards as CSV with the `columns` chosen in their order and the `headers` written for them
/// (none = the ones last chosen), and remembers them and the folder for the next export.
#[tauri::command]
pub fn export_csv(
    state: S,
    id: String,
    path: String,
    columns: Option<Vec<export::CsvColumn>>,
    headers: Option<export::Headers>,
) -> Result<usize> {
    state.export_csv(&id, Path::new(&path), columns, headers, true)
}

impl AppState {
    /// The session's cards as a CSV at `path`. `remember`: the columns, their headers and the folder become the
    /// next export's.
    pub fn export_csv(
        &self,
        id: &str,
        path: &Path,
        columns: Option<Vec<export::CsvColumn>>,
        headers: Option<export::Headers>,
        remember: bool,
    ) -> Result<usize> {
        let last = self.settings.get();
        let columns = columns.unwrap_or(last.csv_columns);
        let headers = export::renamed(headers.unwrap_or(last.csv_headers));
        let items = self.db.items(id)?;
        export::write_csv(&items, path, &columns, &headers)?;
        if remember {
            let folder = path.parent().map(|p| p.to_string_lossy().to_string());
            self.settings.remember(|s| {
                s.csv_columns = export::columns(&columns);
                s.csv_headers = headers;
                s.csv_folder = folder.filter(|f| !f.is_empty());
            })?;
        }
        Ok(items.len())
    }
}

/// Runs (or resumes) the session; with `source: false` only its queued cards are analysed — no new scan,
/// no new files — which is how cards are analysed again.
#[tauri::command]
pub fn run_session(state: S, id: String, source: Option<bool>) -> Result<()> {
    match source {
        Some(false) => state.runner.analyse_queued(&id),
        _ => state.runner.start(&id),
    }
}

#[tauri::command]
pub fn pause_session(state: S, id: String) -> Result<()> {
    state.runner.pause(&id)
}

#[tauri::command]
pub fn stop_session(state: S, id: String) -> Result<()> {
    state.runner.stop(&id)
}

/// Re-queues failed items (or the given ones) so the next run analyses them again.
#[tauri::command]
pub fn retry_items(state: S, id: String, item_ids: Option<Vec<i64>>) -> Result<usize> {
    state.retry_items(&id, item_ids.as_deref())
}

impl AppState {
    pub fn retry_items(&self, id: &str, item_ids: Option<&[i64]>) -> Result<usize> {
        let n = self.db.requeue(id, item_ids)?;
        self.runner.emit_session(id);
        Ok(n)
    }
}

/// Adds prices, grading or crops to the session's identified cards (`item_ids`, else all), without identifying
/// them again: how many go through it.
#[tauri::command]
pub fn add_to_cards(
    state: S,
    id: String,
    item_ids: Option<Vec<i64>>,
    add: AddToCards,
) -> Result<usize> {
    state.add_to_cards(&id, item_ids.as_deref(), &add)
}

impl AppState {
    /// The session takes the tasks on with the chosen engines (its later cards get them too), and its finished
    /// identified cards go through just those stages: a run of the queue only, nothing read from the source.
    pub fn add_to_cards(
        &self,
        id: &str,
        item_ids: Option<&[i64]>,
        add: &AddToCards,
    ) -> Result<usize> {
        if self.runner.is_running(id) {
            return Err(Error::msg(
                "the session is running: wait until it finishes (or stop it), then add to its cards",
            ));
        }
        let session = self.db.session(id)?;
        if !session.options.identifies() {
            return Err(Error::msg(
                "only identified cards can get prices, grading or crops added; this session doesn't identify its cards",
            ));
        }
        let mut options = session.options.clone();
        let mut stages = Vec::new();
        match add.prices {
            Some(Prices::Ximilar) => {
                return Err(Error::msg(
                    "Ximilar's prices come only with its identification: price from eBay's listings or by an AI agent",
                ))
            }
            Some(Prices::Off) | None => {}
            Some(prices) => {
                options.prices = Some(prices);
                options.price_stats = false;
                if let Some(site) = add.ebay_site.as_deref().map(str::trim) {
                    options.ebay_site = site.to_string();
                }
                // The model that says which listings are the card (`ebay_local`).
                if let Some(model) = add.local_model.as_deref().filter(|m| !m.is_empty()) {
                    options.local_model = model.to_string();
                }
                stages.push(Stage::Price);
            }
        }
        match add.grading {
            Some(GradingMode::Off) | None => {}
            Some(mode) => {
                options.grading = mode;
                options.grade_engine = Some(add.grade_engine.unwrap_or(options.grade_engine()));
                if let Some(model) = add.local_model.as_deref().filter(|m| !m.is_empty()) {
                    options.local_model = model.to_string();
                }
                if let Some(scale) = add.condition_mode.as_deref().map(str::trim) {
                    if !scale.is_empty() {
                        options.condition_mode = scale.to_string();
                    }
                }
                stages.push(Stage::Grade);
            }
        }
        if add.crops {
            options.save_crops = true;
            options.crop_engine = Some(add.crop_engine.unwrap_or(options.crop_engine()));
            if let Some(model) = add.local_model.as_deref().filter(|m| !m.is_empty()) {
                options.local_model = model.to_string();
            }
            if let Some(folder) = add.crop_folder.as_deref() {
                options.crop_folder = folder.trim().to_string();
            }
            if let Some(format) = add.crop_format {
                options.crop_format = format;
            }
            if let Some(level) = add.crop_level {
                options.crop_level = level;
            }
            valid_crop_folder(&options, session.source_kind, &session.source_ref)?;
            stages.push(Stage::Crop);
        }
        if stages.is_empty() {
            return Err(Error::msg("choose prices, grading or crops to add"));
        }
        if let Some(service) = add.llm_service {
            // Another service's model wouldn't be known there.
            if service != options.llm_service {
                options.llm_model.clear();
            }
            options.llm_service = service;
        }
        if let Some(model) = &add.llm_model {
            options.llm_model = model.trim().to_string();
        }
        // Whatever the run would refuse is refused before any card is touched.
        self.runner.can_run(&options)?;
        if options.uses_api() {
            self.runner.client()?;
        }
        self.db
            .update_session_meta(id, &session.name, session.id_mode, &options)?;
        // In the order the pass takes them: the cards owe the first of these.
        let stages = options.in_pass_order(stages);
        let ids = self.db.add_stages(id, item_ids, &stages)?;
        for item in &ids {
            self.runner.emit_item(*item);
        }
        self.runner.emit_session(id);
        if !ids.is_empty() {
            self.runner.analyse_queued(id)?;
        }
        Ok(ids.len())
    }
}

#[tauri::command]
pub fn sync_session(state: S, id: String) -> Result<()> {
    state.runner.sync_now(&id)
}

#[tauri::command]
pub fn list_items(state: S, session_id: String) -> Result<Vec<ItemSummary>> {
    state.db.items(&session_id)
}

#[tauri::command]
pub fn get_item(app: AppHandle, state: S, id: i64) -> Result<ItemDetail> {
    let item = state.db.item(id)?;
    show_crops(&app, &item);
    Ok(item)
}

/// The webview is served only files of the app's own folder (`assetProtocol.scope` in `tauri.conf.json`), and crops
/// are saved where the user chose: the card's panel can show them once their folder is allowed. A folder picked in
/// a dialog is allowed too, but only until the app quits.
fn show_crops(app: &AppHandle, item: &ItemDetail) {
    use tauri::Manager;
    let scope = app.asset_protocol_scope();
    for picture in item.crop_images.iter().map(Path::new) {
        if scope.is_allowed(picture) {
            continue;
        }
        if let Some(folder) = picture.parent() {
            if let Err(e) = scope.allow_directory(folder, false) {
                tracing::warn!("cannot show the crops in {}: {e}", folder.display());
            }
        }
    }
}

/// The user picked candidate `index` as the card's match.
#[tauri::command]
pub fn select_match(state: S, id: i64, index: usize) -> Result<ItemDetail> {
    state.runner.pick_match(id, index, &Reviewer::User)
}

/// The most cards one search of the Cards page brings: the page asks for the next ones as the user goes on.
const CARDS_AT_ONCE: usize = 5000;

/// Identified cards of every session for the Cards page (see `Db::search_cards`): `limit` of them after the
/// first `offset`, newest first.
#[tauri::command]
pub fn search_cards(
    state: S,
    query: CardQuery,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<CardSearch> {
    state.db.search_cards(
        &query,
        limit.unwrap_or(1000).min(CARDS_AT_ONCE),
        offset.unwrap_or(0),
    )
}

/// Tells the UI how far a backup is, now and then: every file would be thousands of events.
fn backup_progress(app: tauri::AppHandle) -> impl Fn(backup::Progress) {
    move |p| {
        use tauri::Emitter;
        if p.done == p.total || p.done % 20 == 0 {
            let _ = app.emit("backup-progress", p);
        }
    }
}

/// Writes everything Cardloader keeps into one file (`backup.rs`); with `originals`, the user's own pictures
/// too.
#[tauri::command]
pub async fn export_backup(
    app: tauri::AppHandle,
    state: S<'_>,
    path: String,
    originals: bool,
) -> Result<backup::BackupInfo> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        state.export_backup(Path::new(&path), originals, &backup_progress(app))
    })
    .await
    .map_err(|e| Error::msg(e.to_string()))?
}

/// What a backup file holds, to show before it replaces anything.
#[tauri::command]
pub async fn inspect_backup(path: String) -> Result<backup::BackupInfo> {
    tokio::task::spawn_blocking(move || backup::inspect(Path::new(&path)))
        .await
        .map_err(|e| Error::msg(e.to_string()))?
}

/// Reads a backup, ready to replace everything here when the app starts next (`restart_app`).
#[tauri::command]
pub async fn import_backup(
    app: tauri::AppHandle,
    state: S<'_>,
    path: String,
) -> Result<backup::BackupInfo> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        state.import_backup(Path::new(&path), &backup_progress(app))
    })
    .await
    .map_err(|e| Error::msg(e.to_string()))?
}

/// What `delete_all_data` took away.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedData {
    pub sessions: usize,
    pub cards: i64,
    /// Conversations of the Chat page.
    pub chats: i64,
}

/// Deletes every session and card and the Chat page's conversations, and with `groups` the collections and boxes.
/// The settings and keys stay.
#[tauri::command]
pub async fn delete_all_data(
    state: S<'_>,
    chats: State<'_, Arc<Chats>>,
    groups: bool,
    leave_listings: bool,
) -> Result<DeletedData> {
    // An answer being written would go on calling tools on what is being deleted.
    chats.stop_all();
    state.delete_all_data(groups, leave_listings).await
}

// ---- the Chat page -------------------------------------------------------------------------------

/// The conversations, the one last written in first.
#[tauri::command]
pub fn list_chats(chats: State<Arc<Chats>>) -> Result<Vec<ChatSummary>> {
    chats.list()
}

#[tauri::command]
pub fn get_chat(chats: State<Arc<Chats>>, id: String) -> Result<ChatView> {
    chats.get(&id)
}

/// The user's message: in a conversation, or without `id` as the start of a new one with a model of a service.
/// The answer comes through `chat-updated`.
#[tauri::command]
pub fn send_chat(
    chats: State<Arc<Chats>>,
    id: Option<String>,
    text: String,
    service: Option<LlmService>,
    model: Option<String>,
) -> Result<ChatView> {
    chats.send(id.as_deref(), &text, service, model.as_deref())
}

/// The user's yes or no to a tool that waits for it.
#[tauri::command]
pub fn answer_chat(chats: State<Arc<Chats>>, id: String, call: String, allow: bool) -> Result<()> {
    chats.decide(&id, &call, allow)
}

#[tauri::command]
pub fn stop_chat(chats: State<Arc<Chats>>, id: String) {
    chats.stop(&id);
}

#[tauri::command]
pub fn delete_chat(chats: State<Arc<Chats>>, id: String) -> Result<()> {
    chats.delete(&id)
}

/// Whether the assistant asks before every change ("ask") or runs the "Run & review" tools without asking
/// ("run"); returns what is kept. Nothing else of the settings changes.
#[tauri::command]
pub fn set_chat_mode(state: S, mode: String) -> Result<String> {
    use crate::settings::ChatSettings;
    let mode = match mode.as_str() {
        ChatSettings::RUN => ChatSettings::RUN,
        _ => ChatSettings::ASK,
    };
    state
        .settings
        .remember(|settings| settings.chat.mode = mode.into())?;
    Ok(mode.into())
}

/// Starts the app again: a backup read by `import_backup` is put in place as it starts.
#[tauri::command]
pub fn restart_app(app: tauri::AppHandle, state: S) -> Result<()> {
    if state.runner.busy() {
        return Err(Error::msg(BUSY));
    }
    app.request_restart();
    Ok(())
}

/// The collections and locations in use, and how many sold cards wait to be pulled.
#[tauri::command]
pub fn get_inventory(state: S) -> Result<Inventory> {
    state.db.inventory()
}

/// Puts the cards into a collection, or where they are kept (no `group` = out of any).
#[tauri::command]
pub fn group_items(
    state: S,
    kind: GroupKind,
    item_ids: Vec<i64>,
    group: Option<i64>,
) -> Result<usize> {
    state.group_items(kind, &item_ids, group)
}

/// The collection or location (box) of that name, made if there is none yet, with its badge's colour (empty =
/// the plain one, or the one it has).
#[tauri::command]
pub fn create_group(
    state: S,
    kind: GroupKind,
    name: String,
    color: Option<String>,
) -> Result<CardGroup> {
    state.create_group(kind, &name, color.as_deref().unwrap_or(""))
}

/// A collection's or a location's name and colour. The name of another one joins the two; the answer is the id
/// it has now.
#[tauri::command]
pub fn edit_group(state: S, kind: GroupKind, id: i64, name: String, color: String) -> Result<i64> {
    state.edit_group(kind, id, &name, &color)
}

/// Deletes a collection or a location; its cards stay, in none.
#[tauri::command]
pub fn delete_group(state: S, kind: GroupKind, id: i64) -> Result<usize> {
    state.delete_group(kind, id)
}

/// Marks the cards sold and takes their listings off eBay.
#[tauri::command]
pub fn sell_items(state: S, item_ids: Vec<i64>, sale: SaleInput) -> Result<SoldItems> {
    state.sell_items(&item_ids, &sale)
}

/// Takes the cards' sales back: they are in stock again.
#[tauri::command]
pub fn restock_items(state: S, item_ids: Vec<i64>) -> Result<usize> {
    state.runner.restock_items(&item_ids)
}

/// Sold cards were pulled from where they are kept (the pick list), or with `picked: false` weren't yet.
#[tauri::command]
pub fn pick_items(state: S, item_ids: Vec<i64>, picked: bool) -> Result<usize> {
    state.runner.pick_items(&item_ids, picked)
}

/// The most saved views kept.
const MAX_VIEWS: usize = 50;

/// Keeps the Cards page's saved views as given (each named; one without an id gets one) and returns them.
/// Nothing else of the settings changes, so a draft open in Settings stays as it is.
#[tauri::command]
pub fn save_card_views(state: S, views: Vec<SavedView>) -> Result<Vec<SavedView>> {
    let mut kept = Vec::new();
    for mut view in views.into_iter().take(MAX_VIEWS) {
        view.name = label(&view.name, "a view's name")?;
        if view.name.is_empty() {
            return Err(Error::msg("give the view a name"));
        }
        if view.id.trim().is_empty() {
            view.id = uuid::Uuid::new_v4().simple().to_string();
        }
        kept.push(view);
    }
    state
        .settings
        .remember(|settings| settings.card_views = kept.clone())?;
    Ok(kept)
}

/// Keeps the columns the Cards page's table shows (`None` = the usual ones again) and returns them: the table
/// of the cards, or with `listings` the one of their eBay listings. Nothing else of the settings changes.
#[tauri::command]
pub fn save_card_columns(
    state: S,
    columns: Option<Vec<String>>,
    listings: Option<bool>,
) -> Result<Option<Vec<String>>> {
    let kept = columns.map(|list| {
        let mut kept: Vec<String> = Vec::new();
        for name in list {
            let name = name.trim().to_string();
            if !name.is_empty() && name.len() <= 24 && kept.len() < 24 && !kept.contains(&name) {
                kept.push(name);
            }
        }
        kept
    });
    state
        .settings
        .remember(|settings| match listings.unwrap_or(false) {
            true => settings.listing_columns = kept.clone(),
            false => settings.card_columns = kept.clone(),
        })?;
    Ok(kept)
}

/// The widest and the narrowest a column is kept as.
const COLUMN_WIDTHS: std::ops::RangeInclusive<u32> = 40..=1600;

/// Keeps the widths the user dragged a table's columns to (`table`: cards, listings or session; a column left
/// out is as wide as the table makes it) and returns them. Nothing else of the settings changes.
#[tauri::command]
pub fn save_column_widths(
    state: S,
    table: String,
    widths: BTreeMap<String, u32>,
) -> Result<BTreeMap<String, u32>> {
    let table = table.trim().to_string();
    let plain = |name: &str| !name.is_empty() && name.len() <= 24;
    if !plain(&table) {
        return Err(Error::msg("name the table"));
    }
    let kept: BTreeMap<String, u32> = widths
        .into_iter()
        .filter(|(column, _)| plain(column))
        .take(32)
        .map(|(column, width)| {
            let width = width.clamp(*COLUMN_WIDTHS.start(), *COLUMN_WIDTHS.end());
            (column, width)
        })
        .collect();
    state.settings.remember(|settings| {
        let tables = &mut settings.column_widths;
        if kept.is_empty() {
            tables.remove(&table);
        } else if tables.contains_key(&table) || tables.len() < 8 {
            tables.insert(table.clone(), kept.clone());
        }
    })?;
    Ok(kept)
}

/// A listing's description as a dialog shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionPreview {
    /// As text: paragraphs apart, Cardloader's facts as lines.
    pub text: String,
    /// How long it is as eBay is sent it, its markup included, and the most eBay takes.
    pub length: usize,
    pub limit: usize,
}

/// How a listing's description reads: the card `item_id`'s, or without one the newest identified card's (a
/// made-up one when there is none). `wording`: the wording for every listing, when it isn't saved yet (none =
/// the one in Settings); `own`: the listing's own, when it isn't saved yet (none = the card's). An empty own
/// wording leaves the one for every listing, and an empty one of those Cardloader's description.
#[tauri::command]
pub fn preview_description(
    state: S,
    item_id: Option<i64>,
    wording: Option<String>,
    own: Option<String>,
) -> Result<DescriptionPreview> {
    state.describe(item_id, wording.as_deref(), own.as_deref())
}

/// Opens the system's print dialog for the page shown (the pick list).
#[tauri::command]
pub fn print_page(window: tauri::WebviewWindow) -> Result<()> {
    window.print().map_err(|e| Error::msg(e.to_string()))
}

/// The longest name a collection, a location or a place of sale takes.
const MAX_LABEL: usize = 80;

/// A collection's name, a location or where a card sold, as typed: one line, not too long.
fn label(text: &str, what: &str) -> Result<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > MAX_LABEL {
        return Err(Error::msg(format!(
            "{what} takes at most {MAX_LABEL} characters"
        )));
    }
    Ok(text)
}

/// A collection's or a box's name as typed.
fn group_name(kind: GroupKind, name: &str) -> Result<String> {
    label(
        name,
        match kind {
            GroupKind::Collection => "a collection's name",
            GroupKind::Location => "a box's name",
        },
    )
}

/// A badge colour as the UI names it, or none.
fn badge_color(color: &str) -> Result<&str> {
    let color = color.trim();
    if color.is_empty() || COLLECTION_COLORS.contains(&color) {
        return Ok(color);
    }
    Err(Error::msg(format!(
        "no such colour: {color} (one of {})",
        COLLECTION_COLORS.join(", ")
    )))
}

/// A backup is of everything as it is, and bringing one back replaces everything: not while cards are read.
const BUSY: &str =
    "sessions are running, syncing or exporting: stop them or wait until they are done";

impl AppState {
    /// Writes a backup of everything to `to`.
    pub fn export_backup(
        &self,
        to: &Path,
        originals: bool,
        progress: &dyn Fn(backup::Progress),
    ) -> Result<backup::BackupInfo> {
        if self.runner.busy() {
            return Err(Error::msg(BUSY));
        }
        backup::export(
            &self.db,
            &self.settings.get(),
            &self.runner.data_dir,
            to,
            originals,
            progress,
        )
    }

    /// Reads a backup so that it replaces everything here when the app starts next.
    pub fn import_backup(
        &self,
        from: &Path,
        progress: &dyn Fn(backup::Progress),
    ) -> Result<backup::BackupInfo> {
        if self.runner.busy() {
            return Err(Error::msg(BUSY));
        }
        backup::stage(from, &self.runner.data_dir, &self.settings.get(), progress)
    }

    /// Everything Cardloader keeps but its settings: every session with its cards, sales and the files made for
    /// them, and with `groups` the collections and locations. Running sessions are stopped first. Cards with a
    /// listing on eBay are a reason to refuse, as they are when a card is deleted, unless the listings are to
    /// stay there (`leave_listings`): nothing here could change or end them afterwards.
    pub async fn delete_all_data(&self, groups: bool, leave_listings: bool) -> Result<DeletedData> {
        let on_ebay = self.db.cards_on_ebay()?;
        if on_ebay > 0 && !leave_listings {
            return Err(Error::msg(format!(
                "{on_ebay} card(s) have a listing on eBay: remove them from eBay first, or say that their \
                 listings stay there"
            )));
        }
        let sessions = self.db.sessions()?;
        for session in &sessions {
            self.runner.stop(&session.id)?;
        }
        for session in &sessions {
            self.runner.wait_idle(&session.id).await;
        }
        if self.runner.busy() {
            return Err(Error::msg(BUSY));
        }
        let deleted = DeletedData {
            sessions: sessions.len(),
            cards: self.db.card_count()?,
            chats: self.db.chat_count()?,
        };
        // Off the async threads: a large database is rewritten, and a folder of thousands of pictures removed.
        let blocking = |e: tokio::task::JoinError| Error::msg(e.to_string());
        let db = self.db.clone();
        tokio::task::spawn_blocking(move || db.delete_everything(groups))
            .await
            .map_err(blocking)??;
        if groups {
            // As when one is deleted: a view of a collection that is gone shows every collection.
            let gone = |group: &mut Option<i64>| {
                if group.is_some_and(|id| id != NO_GROUP) {
                    *group = None;
                }
            };
            self.settings.remember(|settings| {
                for view in &mut settings.card_views {
                    gone(&mut view.query.collection_id);
                    gone(&mut view.query.location_id);
                }
            })?;
        }
        // The whole folder, not each session's: what an earlier delete couldn't remove goes too.
        let dir = self.runner.data_dir.join("sessions");
        let folder = dir.clone();
        let files = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(folder))
            .await
            .map_err(blocking)?;
        let files = match files {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
        for session in &sessions {
            self.runner.emit_session_deleted(&session.id);
        }
        files.map_err(|e| {
            Error::msg(format!(
                "everything was deleted from Cardloader, but not every file in {}: {e}",
                dir.display()
            ))
        })?;
        Ok(deleted)
    }

    pub fn group_items(&self, kind: GroupKind, ids: &[i64], group: Option<i64>) -> Result<usize> {
        self.runner.group_items(kind, ids, group)
    }

    /// The collection or location called `name`, made if there is none yet.
    pub fn create_group(&self, kind: GroupKind, name: &str, color: &str) -> Result<CardGroup> {
        let color = badge_color(color)?;
        self.db.create_group(kind, &group_name(kind, name)?, color)
    }

    /// The id of the collection or location an agent or a file names: `None` for no name, a new one for a new
    /// name.
    pub fn group_named(&self, kind: GroupKind, name: &str) -> Result<Option<i64>> {
        if name.trim().is_empty() {
            return Ok(None);
        }
        Ok(Some(self.create_group(kind, name, "")?.id))
    }

    /// A collection's or a location's name and colour. Joined to another by taking its name, the saved views
    /// of this one show that one.
    pub fn edit_group(&self, kind: GroupKind, id: i64, name: &str, color: &str) -> Result<i64> {
        let color = badge_color(color)?;
        let now = self
            .db
            .edit_group(kind, id, &group_name(kind, name)?, color)?;
        if now != id {
            self.views_follow(kind, id, Some(now))?;
        }
        Ok(now)
    }

    pub fn delete_group(&self, kind: GroupKind, id: i64) -> Result<usize> {
        let cards = self.db.delete_group(kind, id)?;
        // A view of one that is gone shows every collection, not the cards without one.
        self.views_follow(kind, id, None)?;
        Ok(cards)
    }

    /// The saved views of a collection or location that is gone show `to` instead.
    fn views_follow(&self, kind: GroupKind, id: i64, to: Option<i64>) -> Result<()> {
        fn of(kind: GroupKind, view: &mut SavedView) -> &mut Option<i64> {
            match kind {
                GroupKind::Collection => &mut view.query.collection_id,
                GroupKind::Location => &mut view.query.location_id,
            }
        }
        let mut views = self.settings.get().card_views;
        if !views.iter_mut().any(|view| *of(kind, view) == Some(id)) {
            return Ok(());
        }
        self.settings.remember(|settings| {
            for view in &mut settings.card_views {
                let group = of(kind, view);
                if *group == Some(id) {
                    *group = to;
                }
            }
        })
    }

    /// Marks the cards sold. A card that is a draft or live on eBay is taken off it, since it can't sell twice:
    /// by the session's eBay job, when the account is connected and eBay isn't busy with the session.
    pub fn sell_items(&self, ids: &[i64], sale: &SaleInput) -> Result<SoldItems> {
        if let Some(p) = sale.price {
            if !p.is_finite() || p < 0.0 {
                return Err(Error::msg("the price must be a positive number"));
            }
        }
        let sale = SaleInput {
            via: label(&sale.via, "where it sold")?,
            at: sale.at.as_deref().map(sold_at).transpose()?,
            ..sale.clone()
        };
        let sold = self.runner.sell_items(ids, &sale)?;
        let mut on_ebay: Vec<(String, Vec<i64>)> = Vec::new();
        for card in &sold {
            let status = card.ebay.as_ref().and_then(|e| e.status);
            if !matches!(
                status,
                Some(EbayStatus::Draft | EbayStatus::Scheduled | EbayStatus::Listed)
            ) {
                continue;
            }
            match on_ebay.iter_mut().find(|(s, _)| *s == card.session_id) {
                Some((_, cards)) => cards.push(card.id),
                None => on_ebay.push((card.session_id.clone(), vec![card.id])),
            }
        }
        let connected = self.settings.view().ebay_connected;
        let mut out = SoldItems {
            sold: sold.len(),
            ..Default::default()
        };
        for (session, cards) in on_ebay {
            let n = cards.len();
            let started = connected && self.runner.ebay_start(&session, Job::Remove(cards)).is_ok();
            if started {
                out.ending += n;
            } else {
                out.still_listed += n;
            }
        }
        Ok(out)
    }
}

/// When cards sold, as stored: the time given (RFC 3339), or noon UTC of a date (`2026-12-10`), so the day is the
/// same wherever it is read.
fn sold_at(text: &str) -> Result<String> {
    let text = text.trim();
    if let Ok(time) = chrono::DateTime::parse_from_rfc3339(text) {
        return Ok(time
            .with_timezone(&chrono::Utc)
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
    }
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map(|day| format!("{day}T12:00:00.000Z"))
        .map_err(|_| Error::msg("the date of a sale is written like 2026-12-10"))
}

/// Saves what the user typed for a card: its fields and price (once identified), notes and location.
#[tauri::command]
pub fn update_item(state: S, id: i64, edit: ItemEdit) -> Result<ItemDetail> {
    state.runner.edit_item(id, edit, &Reviewer::User)
}

/// The listing titles of the cards named (else of the newest cards, else of made-up ones): as they are, with
/// templates not saved yet, or as a change to many cards would make them.
#[tauri::command]
pub fn preview_titles(state: S, query: TitleQuery) -> Result<Vec<TitlePreview>> {
    state.preview_titles(query)
}

/// Adds a text to the listing titles or a field of many cards at once.
#[tauri::command]
pub fn edit_items(state: S, item_ids: Vec<i64>, edit: BulkEdit) -> Result<EditedItems> {
    state.edit_items(&item_ids, &edit, &Reviewer::User)
}

/// How many cards the template editor shows when none are named.
const TITLE_EXAMPLES: usize = 6;

impl AppState {
    pub fn preview_titles(&self, query: TitleQuery) -> Result<Vec<TitlePreview>> {
        let templates = match query.templates {
            Some(drafts) => title::normalized(drafts),
            None => self.settings.get().titles,
        };
        let (cards, made_up) = match &query.item_ids {
            Some(ids) => (self.summaries(ids), false),
            None => {
                let newest: Vec<ItemSummary> = self
                    .db
                    .search_cards(&CardQuery::default(), TITLE_EXAMPLES, 0)?
                    .cards
                    .into_iter()
                    .map(|c| c.item)
                    .collect();
                match newest.is_empty() {
                    true => (title::samples(), true),
                    false => (newest, false),
                }
            }
        };
        // Each card's session may have chosen its template.
        let mut sessions = HashMap::new();
        Ok(cards
            .iter()
            .map(|card| {
                let titles = self.titles_of(card, &templates, &mut sessions);
                TitlePreview {
                    item_id: (!made_up).then_some(card.id),
                    ..title::preview(card, query.edit.as_ref(), titles)
                }
            })
            .collect())
    }

    /// One change for many cards, of any sessions. A card that can't take it (its title would be too long, it
    /// isn't identified) is skipped; one that has the text already isn't counted.
    pub fn edit_items(&self, ids: &[i64], edit: &BulkEdit, by: &Reviewer) -> Result<EditedItems> {
        if edit.text.trim().is_empty() && edit.place != EditPlace::Replace {
            return Err(Error::msg("enter the text to add"));
        }
        let templates = self.settings.get().titles;
        let mut sessions = HashMap::new();
        let mut edits = Vec::new();
        let mut skipped = 0;
        for card in self.summaries(ids) {
            let titles = self.titles_of(&card, &templates, &mut sessions);
            match title::apply(edit, &card, titles) {
                Ok(Some(after)) => edits.push((card.id, after)),
                Ok(None) => {}
                Err(_) => skipped += 1,
            }
        }
        Ok(EditedItems {
            changed: self.runner.edit_items(edits, by)?,
            skipped,
        })
    }

    /// `templates` as the card's session uses them (`title::for_session`), read once per session into `sessions`.
    fn titles_of<'a>(
        &self,
        card: &ItemSummary,
        templates: &[TitleTemplate],
        sessions: &'a mut HashMap<String, Vec<TitleTemplate>>,
    ) -> &'a [TitleTemplate] {
        sessions.entry(card.session_id.clone()).or_insert_with(|| {
            let session = self.db.session(&card.session_id);
            let chosen = session.map(|s| s.options.title_template);
            title::for_session(templates, &chosen.unwrap_or_default())
        })
    }

    /// The cards of `ids` there are, in that order.
    fn summaries(&self, ids: &[i64]) -> Vec<ItemSummary> {
        ids.iter()
            .filter_map(|&id| self.db.item_summary(id).ok())
            .collect()
    }
}

/// Turns a card's image upright when Ximilar found it upside down (cardloader's copies, never the user's files).
#[tauri::command]
pub fn turn_item(state: S, id: i64) -> Result<ItemDetail> {
    state.runner.turn_item(id)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnedItems {
    pub turned: usize,
    /// Cards that weren't upside down, left as they are.
    pub skipped: usize,
}

/// Turns upright those of the cards Ximilar found upside down (front and back).
#[tauri::command]
pub fn turn_items(state: S, item_ids: Vec<i64>) -> Result<TurnedItems> {
    let (turned, skipped) = state.runner.turn_items(&item_ids)?;
    Ok(TurnedItems { turned, skipped })
}

/// Accepts the cards' matches, or with `reviewed: false` takes that back.
#[tauri::command]
pub fn review_items(
    state: S,
    session_id: String,
    item_ids: Vec<i64>,
    reviewed: bool,
) -> Result<usize> {
    state
        .runner
        .review_items(&session_id, &item_ids, reviewed, &Reviewer::User)
}

/// Deletes cards from a stopped session; running the folder again doesn't bring them back.
#[tauri::command]
pub fn delete_items(state: S, session_id: String, item_ids: Vec<i64>) -> Result<usize> {
    state.runner.delete_items(&session_id, &item_ids)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    /// Where sessions, thumbnails and the database are kept.
    pub data_dir: String,
    pub data_bytes: u64,
}

/// The app's version and its data folder with the space it takes.
#[tauri::command]
pub async fn app_info(app: AppHandle, state: S<'_>) -> Result<AppInfo> {
    let dir = state.runner.data_dir.clone();
    let walk = dir.clone();
    let data_bytes = tokio::task::spawn_blocking(move || folder_size(&walk))
        .await
        .unwrap_or(0);
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: dir.to_string_lossy().into_owned(),
        data_bytes,
    })
}

/// A newer release of the app, or None.
#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<Option<UpdateInfo>> {
    updates.check(&app).await
}

/// Installs the update the last check found and restarts the app; refused while sessions run.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: S<'_>,
    updates: State<'_, Updates>,
) -> Result<()> {
    let runner = state.runner.clone();
    updates.install(&app, || runner.busy()).await
}

fn folder_size(dir: &std::path::Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => folder_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// How many images a folder holds — shown when picking it.
#[tauri::command]
pub fn count_images(path: String) -> Result<usize> {
    Ok(source::list_images(std::path::Path::new(&path))?.len())
}

// ---- local models -------------------------------------------------------------------------------

#[tauri::command]
pub fn list_models(state: S) -> Vec<ModelStatus> {
    state.runner.local.list()
}

/// Starts (or resumes) a download; progress arrives as `model-updated` events.
#[tauri::command]
pub fn download_model(state: S, id: String) -> Result<ModelStatus> {
    if !local::supported() {
        return Err(Error::msg(
            "this build of cardloader can't run local models",
        ));
    }
    state.runner.local.download(&id)
}

/// The CPU and GPUs local models can run on, and where the loaded model runs.
#[tauri::command]
pub async fn local_devices(state: S<'_>) -> Result<local::DeviceList> {
    let local = state.runner.local.clone();
    // Listing starts llama.cpp (and its GPU drivers) the first time: off the async threads.
    tokio::task::spawn_blocking(move || local.device_list())
        .await
        .map_err(|e| Error::msg(e.to_string()))
}

#[tauri::command]
pub fn cancel_model_download(state: S, id: String) {
    state.runner.local.cancel(&id);
}

#[tauri::command]
pub async fn delete_model(state: S<'_>, id: String) -> Result<ModelStatus> {
    state.runner.local.delete(&id).await
}

/// Runs the local model on the cards Ximilar identified in a session and reports how often they agree.
/// Each finished card arrives as a `compare-progress` event; the session itself is not changed.
#[tauri::command]
pub async fn compare_local(
    app: AppHandle,
    state: S<'_>,
    session_id: String,
    run_id: String,
    model: Option<String>,
) -> Result<CompareReport> {
    use tauri::Emitter;
    state
        .compare_local(&session_id, &run_id, model, |done, total, row| {
            let _ = app.emit(
                "compare-progress",
                serde_json::json!({"runId": run_id, "done": done, "total": total, "row": row}),
            );
        })
        .await
}

impl AppState {
    /// `compare_local`, which `cancel_compare` stops by `run_id`. `progress` gets each card's row with how many
    /// cards are done of how many.
    pub async fn compare_local(
        &self,
        session_id: &str,
        run_id: &str,
        model: Option<String>,
        progress: impl Fn(usize, usize, &CompareRow),
    ) -> Result<CompareReport> {
        let model = model.unwrap_or_else(|| self.settings.get().local_model);
        if !self.runner.local.is_ready(&model) {
            return Err(Error::msg("download this model in Settings first"));
        }
        let cancel = CancellationToken::new();
        let comparing = &self.runner.local.comparing;
        comparing
            .lock()
            .unwrap()
            .insert(run_id.to_string(), cancel.clone());
        let report = self
            .compare_cards(session_id, &model, &cancel, progress)
            .await;
        comparing.lock().unwrap().remove(run_id);
        report
    }

    async fn compare_cards(
        &self,
        session_id: &str,
        model: &str,
        cancel: &CancellationToken,
        progress: impl Fn(usize, usize, &CompareRow),
    ) -> Result<CompareReport> {
        let items: Vec<ItemSummary> = self
            .db
            .items(session_id)?
            .into_iter()
            .filter(|i| {
                i.status == ItemStatus::Done
                    && !i.card.name.is_empty()
                    && !matches!(
                        i.confidence.as_deref(),
                        Some(local::identify::LOCAL_CONFIDENCE | LLM_CONFIDENCE)
                    )
            })
            .collect();
        let mut report = CompareReport {
            model: model.to_string(),
            ..Default::default()
        };
        let total = items.len();
        // As a local session would read them: of the same kind, with the back when this one sent Ximilar both sides.
        let session = self.db.session(session_id)?;
        for item in items {
            if cancel.is_cancelled() {
                report.cancelled = true;
                break;
            }
            // A card deleted since the list was read gets a row saying so; the others still count.
            let read = match self.db.item(item.id) {
                Ok(detail) => {
                    let image = detail
                        .preview_path
                        .clone()
                        .unwrap_or_else(|| item.front_path.clone());
                    let back = detail
                        .back_preview_path
                        .as_deref()
                        .filter(|_| session.options.both_sides)
                        .map(std::path::Path::new);
                    self.runner
                        .local
                        .identify(model, std::path::Path::new(&image), back, session.id_mode)
                        .await
                }
                Err(Error::Db(rusqlite::Error::QueryReturnedNoRows)) => {
                    Err(Error::msg("the card was deleted"))
                }
                Err(e) => Err(e),
            };
            let row = match read {
                Ok((rec, raw)) => CompareRow {
                    item_id: item.id,
                    seq: item.seq,
                    ximilar: item.card.full_name.clone(),
                    local: rec.card.full_name.clone(),
                    name_matches: compare::names_match(&item.card.name, &rec.card.name),
                    number_matches: compare::numbers_match(
                        &item.card.card_number,
                        &rec.card.card_number,
                    ),
                    seconds: raw["seconds"].as_f64().unwrap_or_default(),
                    error: None,
                },
                Err(e) => CompareRow {
                    item_id: item.id,
                    seq: item.seq,
                    ximilar: item.card.full_name.clone(),
                    local: String::new(),
                    name_matches: false,
                    number_matches: false,
                    seconds: 0.0,
                    error: Some(e.to_string()),
                },
            };
            report.add(row.clone(), &item.card.card_number);
            progress(report.cards, total, &row);
        }
        Ok(report)
    }
}

#[tauri::command]
pub fn cancel_compare(state: S, run_id: String) {
    if let Some(cancel) = state.runner.local.comparing.lock().unwrap().get(&run_id) {
        cancel.cancel();
    }
}

// ---- scanners ------------------------------------------------------------------------------------

#[tauri::command]
pub fn scanner_support(app: AppHandle) -> scanner::ScannerSupport {
    scanner::support(&app)
}

#[tauri::command]
pub async fn list_scanners(app: AppHandle) -> Result<Vec<scanner::DeviceInfo>> {
    scanner::list_devices(&app).await
}

/// Opens the scanner driver's own settings dialog (TWAIN); every later scan uses what is set there.
#[tauri::command]
pub async fn scanner_driver_settings(app: AppHandle, device: String) -> Result<bool> {
    scanner::configure(&app, &device).await
}

// ---- eBay ----------------------------------------------------------------------------------------

/// Stores the Cert ID (client secret) of the user's eBay keyset; empty clears it.
#[tauri::command]
pub fn set_ebay_cert(state: S, cert_id: String) -> Result<SettingsView> {
    state.settings.set_secret(Secret::EbayCert, &cert_id)?;
    Ok(state.settings.view())
}

/// Signs the seller in on eBay's consent page (in a window of its own) and keeps the login.
#[tauri::command]
pub async fn ebay_connect(app: AppHandle, state: S<'_>) -> Result<SettingsView> {
    let cfg = state.settings.get().ebay;
    if let Some(missing) = ebay::keyset_missing(&cfg, &state.settings) {
        return Err(Error::msg(missing));
    }
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    let url = ebay::authorize_url(&cfg, &nonce)?;
    let code = ebay::consent_in_window(&app, url, nonce).await?;
    finish_connect(&state, &code).await
}

/// Connects with what the user pasted from eBay's "authorization successful" page (the address or the code),
/// when the consent window can't finish on its own.
#[tauri::command]
pub async fn ebay_connect_with(state: S<'_>, text: String) -> Result<SettingsView> {
    let cfg = state.settings.get().ebay;
    if let Some(missing) = ebay::keyset_missing(&cfg, &state.settings) {
        return Err(Error::msg(missing));
    }
    let code = ebay::code_from_text(&text)
        .ok_or_else(|| Error::msg("paste the address eBay showed after you agreed"))?;
    finish_connect(&state, &code).await
}

async fn finish_connect(state: &S<'_>, code: &str) -> Result<SettingsView> {
    let cfg = state.settings.get().ebay;
    let cert = state
        .settings
        .secret(Secret::EbayCert)
        .ok_or_else(|| Error::msg("enter the Cert ID first"))?;
    let tokens = ebay::exchange_code(&cfg, &cert, code)
        .await
        .map_err(|e| Error::msg(format!("eBay didn't accept the sign-in: {e}")))?;
    let refresh = tokens
        .refresh
        .clone()
        .ok_or_else(|| Error::msg("eBay sent no refresh token"))?;
    state.settings.set_secret(Secret::EbayRefresh, &refresh)?;
    state.runner.ebay.remember(&refresh, &tokens).await;
    let client = state.runner.ebay.client(&state.settings).await?;
    let username = ebay::username(&client).await;
    state.settings.update_ebay(|e| e.username = username)?;
    Ok(state.settings.view())
}

#[tauri::command]
pub async fn ebay_disconnect(state: S<'_>) -> Result<SettingsView> {
    state.settings.set_secret(Secret::EbayRefresh, "")?;
    state.runner.ebay.forget().await;
    state.settings.update_ebay(|e| e.username = None)?;
    Ok(state.settings.view())
}

/// The connected seller's business policies on a site (`marketplace`, else the saved one) and locations, to choose
/// from: the Settings page asks for the site chosen there before it is saved.
#[tauri::command]
pub async fn ebay_setup(state: S<'_>, marketplace: Option<String>) -> Result<EbaySetup> {
    let client = state.ebay_selling(marketplace.as_deref()).await?;
    let username = state.settings.get().ebay.username;
    Ok(ebay::setup(&client, username).await?)
}

/// Turns on business policies for the seller (listings need them).
#[tauri::command]
pub async fn ebay_opt_in(state: S<'_>, marketplace: Option<String>) -> Result<EbaySetup> {
    let client = state.ebay_selling(marketplace.as_deref()).await?;
    ebay::opt_in(&client).await?;
    let username = state.settings.get().ebay.username;
    Ok(ebay::setup(&client, username).await?)
}

/// Adds the place cards ship from and uses it for listings.
#[tauri::command]
pub async fn ebay_create_location(
    state: S<'_>,
    postal_code: String,
    country: String,
    marketplace: Option<String>,
) -> Result<EbaySetup> {
    let postal_code = postal_code.trim();
    let country = country.trim().to_ascii_uppercase();
    if postal_code.is_empty()
        || country.len() != 2
        || !country.chars().all(|c| c.is_ascii_alphabetic())
    {
        return Err(Error::msg(
            "enter a postal code and a two-letter country code such as US",
        ));
    }
    let client = state.ebay_selling(marketplace.as_deref()).await?;
    let key = ebay::create_location(&client, postal_code, &country).await?;
    state.settings.update_ebay(|e| e.location_key = key)?;
    let username = state.settings.get().ebay.username;
    Ok(ebay::setup(&client, username).await?)
}

/// How each identified card of a session would be listed.
#[tauri::command]
pub fn ebay_preview(state: S, session_id: String) -> Result<Vec<ebay_listing::Preview>> {
    state.ebay_preview(&session_id)
}

/// The same for cards of any sessions (the Cards page's listings), in the order asked.
#[tauri::command]
pub fn ebay_preview_cards(state: S, item_ids: Vec<i64>) -> Vec<ebay_listing::Preview> {
    state.ebay_preview_cards(&item_ids)
}

/// Creates (or updates) unpublished offers for the cards at the given prices. Without a session the cards may
/// be of several: each session's are its own job.
#[tauri::command]
pub fn ebay_create_drafts(
    state: S,
    session_id: Option<String>,
    items: Vec<DraftItem>,
    condition: Option<CardCondition>,
) -> Result<()> {
    state.ebay_create_drafts(session_id.as_deref(), items, condition)
}

/// What the user sets for cards' eBay listings (price, condition, Best Offer, shipping policy); a listing on
/// eBay reads as changed until it is updated there.
#[tauri::command]
pub fn plan_listings(state: S, edits: Vec<ListingEdit>) -> Result<usize> {
    state.plan_listings(&edits)
}

/// Sends eBay the cards' listings as they read now, onto the offers they have. Without a session the cards
/// may be of several.
#[tauri::command]
pub fn ebay_update(state: S, session_id: Option<String>, item_ids: Vec<i64>) -> Result<()> {
    state.ebay_update(session_id.as_deref(), item_ids)
}

/// A change to what one card's eBay listing asks; a part left out stays as it is.
#[derive(Debug, Clone, Default, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct ListingEdit {
    pub item_id: i64,
    /// The price asked, in the currency of the site the card is listed on (or would be: the one sold on).
    /// 0: none of its own, which is its offer's price, else the card's.
    pub price: Option<f64>,
    /// An ungraded card's condition: near_mint, excellent, very_good or poor; "" = not chosen.
    pub condition: Option<String>,
    /// A few words on an ungraded card's condition (eBay's condition description, at most 1000 characters).
    pub condition_note: Option<String>,
    /// Buyers may make an offer (Best Offer).
    pub best_offer: Option<bool>,
    /// Offers of this percent of the price or more are accepted at once (1 to 99; 0 = none are).
    pub accept_percent: Option<f64>,
    /// Offers under this percent of the price are declined at once (1 to 99, under `acceptPercent`; 0 = none).
    pub decline_percent: Option<f64>,
    /// The id of the eBay shipping policy this listing is sold under; "" = the one in Settings.
    pub shipping_policy: Option<String>,
    /// The language the card is printed in, as the ISO 639 code of one eBay lists (en, ja, de, fr, it, es, pt,
    /// ko, zh, …), for the "Language" item specific of trading and sports cards; "" = not said.
    pub language: Option<String>,
    /// Where the card was made, as an ISO 3166 code (JP, US, BE, …), for "Country of Origin"; "" = not said.
    pub country: Option<String>,
    /// Whether the card is signed ("Autographed"): "yes" or "no"; "" = as the card's features say.
    pub autographed: Option<String>,
    /// eBay's "Vintage": "yes" or "no"; "" = not said.
    pub vintage: Option<String>,
    /// The seller's own label for the listing (eBay's SKU, shown to the seller as "custom label"): at most 50
    /// letters, digits, - _ and ., one no other card has; "" = Cardloader's own. Only for a card that has no
    /// listing on eBay yet: a listing keeps the label it was prepared under until it is removed.
    pub sku: Option<String>,
    /// This listing's own description: plain text (at most 3000 characters) whose lines may name parts of the
    /// card in braces as title templates do ({name}, {set}, {number}, {year}, {grade}, …, also {title} and
    /// {certificate}); {details} stands for Cardloader's own description. "" = the wording in Settings.
    pub description: Option<String>,
}

/// Publishes the session's drafts, or the given cards' (of any sessions, without one): they go live on eBay,
/// now or at `start`.
#[tauri::command]
pub fn ebay_publish(
    state: S,
    session_id: Option<String>,
    item_ids: Option<Vec<i64>>,
    start: Option<String>,
) -> Result<()> {
    state.ebay_publish(session_id.as_deref(), item_ids, start.as_deref())
}

/// Reads the session's listings back from eBay (at most every few minutes unless `force`).
#[tauri::command]
pub fn ebay_refresh(state: S, session_id: String, force: bool) -> Result<()> {
    state.ebay_refresh(&session_id, force)
}

impl AppState {
    /// The eBay client, selling on `marketplace` when one is given.
    async fn ebay_selling(&self, marketplace: Option<&str>) -> Result<ebay::client::EbayClient> {
        let client = self.runner.ebay.client(&self.settings).await?;
        Ok(match marketplace.filter(|m| !m.trim().is_empty()) {
            Some(m) => client.selling_on(site_of(m)),
            None => client,
        })
    }

    /// How each card of a session that can be listed would be (see `listing_previews`).
    pub fn ebay_preview(&self, session_id: &str) -> Result<Vec<ebay_listing::Preview>> {
        let cards: Vec<ItemSummary> = self
            .db
            .items(session_id)?
            .into_iter()
            .filter(|i| i.status == ItemStatus::Done && i.sold.is_none())
            .collect();
        Ok(self.listing_previews(&cards))
    }

    /// The same for the cards of `ids` there are, of any sessions and whatever became of them.
    pub fn ebay_preview_cards(&self, ids: &[i64]) -> Vec<ebay_listing::Preview> {
        self.listing_previews(&self.summaries(ids))
    }

    /// See `preview_description`.
    pub fn describe(
        &self,
        item_id: Option<i64>,
        wording: Option<&str>,
        own: Option<&str>,
    ) -> Result<DescriptionPreview> {
        let mut settings = self.settings.get();
        let mut card = match item_id {
            Some(id) => self.db.item_summary(id)?,
            None => {
                let newest = self.db.search_cards(&CardQuery::default(), 1, 0)?;
                match newest.cards.into_iter().next() {
                    Some(card) => card.item,
                    None => title::samples().remove(0),
                }
            }
        };
        let site = ebay_listing::site_for(&card, site_of(&settings.ebay.marketplace));
        let mut sessions = HashMap::new();
        let titles = self.titles_of(&card, &settings.titles, &mut sessions);
        let listing = ebay_listing::plan(&card, titles).map_err(Error::msg)?;
        if let Some(wording) = wording {
            settings.ebay.description = ebay_listing::own_description(wording);
        }
        if let Some(own) = own {
            card.listing_plan.description = ebay_listing::own_description(own);
        }
        let template = ebay_listing::description_template(&card, &settings.ebay);
        let sent = ebay_listing::described(&card, &listing, site.words, template);
        Ok(DescriptionPreview {
            text: ebay_listing::described_text(&card, &listing, site.words, template),
            length: sent.chars().count(),
            limit: ebay_listing::MAX_DESCRIPTION,
        })
    }

    /// Each card as its eBay listing: titled by its session's templates, on the site its offer is on, else the
    /// selling site, and priced in that site's currency.
    fn listing_previews(&self, cards: &[ItemSummary]) -> Vec<ebay_listing::Preview> {
        let settings = self.settings.get();
        let selling = site_of(&settings.ebay.marketplace);
        let mut sessions = HashMap::new();
        let ids: Vec<i64> = cards.iter().map(|card| card.id).collect();
        let labels = self.db.labels(&ids).unwrap_or_default();
        cards
            .iter()
            .map(|card| {
                let titles = self.titles_of(card, &settings.titles, &mut sessions);
                let site = ebay_listing::site_for(card, selling);
                let mut preview = ebay_listing::preview(card, titles, site, &settings.ebay);
                if let Some((event_id, kept)) = labels.get(&card.id) {
                    preview.sku = ebay_listing::label(
                        kept.as_deref(),
                        &card.listing_plan.sku,
                        &card.session_id,
                        event_id,
                        site,
                    );
                }
                preview
            })
            .collect()
    }

    /// Starts an eBay job for each session the cards are of (a job is a session's), with that session's cards
    /// in the order given. None starts unless every one can: a session that runs or that eBay is busy with is
    /// named instead.
    fn ebay_start_each(&self, ids: &[i64], job: impl Fn(Vec<i64>) -> Job) -> Result<()> {
        let mut sessions: Vec<(String, Vec<i64>)> = Vec::new();
        for card in self.summaries(ids) {
            match sessions.iter_mut().find(|(s, _)| *s == card.session_id) {
                Some((_, cards)) => cards.push(card.id),
                None => sessions.push((card.session_id, vec![card.id])),
            }
        }
        if sessions.is_empty() {
            return Err(Error::msg("choose the cards"));
        }
        for (id, _) in &sessions {
            self.runner.ebay_free(id).map_err(|why| {
                let name = self.db.session(id).map(|s| s.name).unwrap_or_default();
                Error::msg(format!("session \"{name}\": {why}"))
            })?;
        }
        for (id, cards) in sessions {
            self.runner.ebay_start(&id, job(cards))?;
        }
        Ok(())
    }

    pub fn ebay_ready(&self) -> Result<()> {
        let view = self.settings.view();
        if !view.ebay_connected {
            return Err(Error::msg("connect your eBay account in Settings first"));
        }
        match ebay_listing::setup_missing(&view.settings.ebay) {
            Some(missing) => Err(Error::msg(missing)),
            None => Ok(()),
        }
    }

    /// Prepares the cards' listings at the given prices: a session's cards, or without one those of any
    /// sessions, each session's as its own job.
    pub fn ebay_create_drafts(
        &self,
        session_id: Option<&str>,
        items: Vec<DraftItem>,
        condition: Option<CardCondition>,
    ) -> Result<()> {
        self.ebay_ready()?;
        if items.is_empty() {
            return Err(Error::msg("choose the cards to list"));
        }
        if let Some(bad) = items
            .iter()
            .find(|i| !(i.price.is_finite() && i.price > 0.0))
        {
            let seq = self
                .db
                .item_summary(bad.item_id)
                .map(|i| i.seq)
                .unwrap_or(0);
            return Err(Error::msg(format!("card #{seq} needs a price")));
        }
        let Some(session_id) = session_id else {
            let ids: Vec<i64> = items.iter().map(|i| i.item_id).collect();
            return self.ebay_start_each(&ids, |cards| Job::Drafts {
                items: items
                    .iter()
                    .filter(|i| cards.contains(&i.item_id))
                    .cloned()
                    .collect(),
                condition,
            });
        };
        self.runner
            .ebay_start(session_id, Job::Drafts { items, condition })
            .map(|_| ())
    }

    /// Listings that went to eBay before fingerprints were kept (migration 023) get the one they read as now,
    /// once, at the start: what eBay was sent of them isn't known, and without one a change made here would
    /// never show nor be sent before publishing. So eBay is taken to have them as they read at this moment,
    /// a change made before it left unsent as it was. Listings on another site than the one sold on stay
    /// without (`listing::changed` doesn't read them). Returns how many got one.
    pub fn baseline_listings(&self) -> Result<usize> {
        let settings = self.settings.get();
        let site = site_of(&settings.ebay.marketplace);
        let mut sessions = HashMap::new();
        let mut done = 0;
        for card in self.summaries(&self.db.listings_without_fingerprint()?) {
            if card.ebay.as_ref().is_none_or(|e| e.marketplace != site.id) {
                continue;
            }
            let titles = self.titles_of(&card, &settings.titles, &mut sessions);
            let (Ok(listing), Some(price)) = (
                ebay_listing::plan(&card, titles),
                ebay_listing::asking(&card, site),
            ) else {
                continue;
            };
            let condition = ebay_listing::condition_of(&card);
            let sent =
                ebay_listing::fingerprint(&card, &listing, &settings.ebay, site, condition, price);
            self.db.set_ebay_sent(card.id, &sent)?;
            done += 1;
        }
        Ok(done)
    }

    /// Keeps what the user set for cards' eBay listings (`ListingPlan`); returns how many changed. Nothing is
    /// sent to eBay: a listing there reads as changed (`listing::changed`) until `ebay_update`, or until it is
    /// published.
    pub fn plan_listings(&self, edits: &[ListingEdit]) -> Result<usize> {
        let selling = site_of(&self.settings.get().ebay.marketplace);
        let percent = |given: Option<f64>, was: Option<f64>| -> Result<Option<f64>> {
            match given {
                None => Ok(was),
                Some(0.0) => Ok(None),
                Some(p) if p.is_finite() && (1.0..100.0).contains(&p) => Ok(Some(p)),
                Some(_) => Err(Error::msg("a share of the price is 1 to 99 percent")),
            }
        };
        // A code as the list spells it, "" for none; one eBay doesn't list is refused.
        let code = |given: &str, list: &[ebay::lists::Row], what: &str| -> Result<String> {
            let given = given.trim();
            match list.iter().find(|(c, _)| c.eq_ignore_ascii_case(given)) {
                Some((code, _)) => Ok(code.to_string()),
                None if given.is_empty() => Ok(String::new()),
                None => Err(Error::msg(format!(
                    "\"{given}\" is no {what} eBay lists: give its ISO code"
                ))),
            }
        };
        let yes_no = |given: &str| -> Result<Option<bool>> {
            match given.trim().to_ascii_lowercase().as_str() {
                "" => Ok(None),
                "yes" => Ok(Some(true)),
                "no" => Ok(Some(false)),
                other => Err(Error::msg(format!("\"{other}\" is neither yes nor no"))),
            }
        };
        let mut plans = Vec::new();
        // The labels this call gives: no two cards may share one.
        let mut labels: Vec<String> = Vec::new();
        for edit in edits {
            let card = self.db.item_summary(edit.item_id)?;
            let site = ebay_listing::site_for(&card, selling);
            let mut plan = card.listing_plan.clone();
            if let Some(label) = &edit.sku {
                let label = ebay_listing::own_sku(label).map_err(Error::msg)?;
                if label != plan.sku {
                    // eBay keeps an offer under the SKU it was made with.
                    if self.db.item(card.id)?.ebay_offer_id.is_some() {
                        return Err(Error::msg(
                            "this card's listing is on eBay under its label: remove the listing to give it another",
                        ));
                    }
                    let given = labels.iter().any(|l| l.eq_ignore_ascii_case(&label));
                    if !label.is_empty() && (given || self.db.sku_taken(&label, card.id)?) {
                        return Err(Error::msg(format!("another card has the label {label}")));
                    }
                    labels.push(label.clone());
                    plan.sku = label;
                }
            }
            if let Some(text) = &edit.description {
                if text.trim().chars().count() > ebay_listing::MAX_DESCRIPTION_TEMPLATE {
                    return Err(Error::msg(
                        "a description of your own is at most 3000 characters",
                    ));
                }
                plan.description = ebay_listing::own_description(text);
            }
            if let Some(price) = edit.price {
                if !price.is_finite() || price < 0.0 {
                    return Err(Error::msg("the price must be a positive number"));
                }
                let price = (price * 100.0).round() / 100.0;
                // The price its offer has is no change to ask for.
                let offered = card.ebay.as_ref().filter(|e| e.currency == site.currency);
                let own = price > 0.0 && offered.and_then(|e| e.price) != Some(price);
                plan.price = own.then_some(price);
                plan.currency = match own {
                    true => site.currency.into(),
                    false => String::new(),
                };
            }
            if let Some(condition) = edit.condition.as_deref().map(str::trim) {
                let known = CardCondition::parse(condition).as_str() == condition;
                if !condition.is_empty() && !known {
                    return Err(Error::msg(format!("\"{condition}\" is no condition")));
                }
                plan.condition = condition.into();
            }
            if let Some(note) = &edit.condition_note {
                let note = note.split_whitespace().collect::<Vec<_>>().join(" ");
                if note.chars().count() > ebay_listing::MAX_CONDITION_NOTE {
                    return Err(Error::msg("eBay takes 1000 characters on a condition"));
                }
                plan.condition_note = note;
            }
            plan.best_offer = edit.best_offer.unwrap_or(plan.best_offer);
            plan.accept_percent = percent(edit.accept_percent, plan.accept_percent)?;
            plan.decline_percent = percent(edit.decline_percent, plan.decline_percent)?;
            if let (Some(accept), Some(decline)) = (plan.accept_percent, plan.decline_percent) {
                if decline >= accept {
                    return Err(Error::msg(
                        "offers are declined under a lower price than they are accepted at",
                    ));
                }
            }
            if let Some(policy) = edit.shipping_policy.as_deref().map(str::trim) {
                plan.shipping_policy = policy.into();
                plan.shipping_site = match policy.is_empty() {
                    true => String::new(),
                    false => site.id.into(),
                };
            }
            if let Some(language) = &edit.language {
                plan.language = code(language, ebay::lists::LANGUAGES, "language")?;
            }
            if let Some(country) = &edit.country {
                plan.country = code(country, ebay::lists::COUNTRIES, "country")?;
            }
            if let Some(signed) = &edit.autographed {
                plan.autographed = yes_no(signed)?;
            }
            if let Some(vintage) = &edit.vintage {
                plan.vintage = yes_no(vintage)?;
            }
            if plan != card.listing_plan {
                plans.push((card.id, plan));
            }
        }
        // All or none: a change refused above has kept the others from being saved.
        for (id, plan) in &plans {
            self.db.set_ebay_plan(*id, plan, None)?;
            self.runner.emit_item(*id);
        }
        Ok(plans.len())
    }

    /// Brings the cards' listings on eBay up to date with what they read now. A session's cards, or without
    /// one those of any sessions.
    pub fn ebay_update(&self, session_id: Option<&str>, ids: Vec<i64>) -> Result<()> {
        self.ebay_ready()?;
        match session_id {
            Some(id) => self.runner.ebay_start(id, Job::Update(ids)).map(|_| ()),
            None => self.ebay_start_each(&ids, Job::Update),
        }
    }

    /// Publishes drafts: live at once, or at `start` (RFC 3339), until which eBay keeps them from buyers. With
    /// a start, the cards named that are scheduled already are moved to it. A session's drafts (all, or the
    /// cards named), or without a session the cards named, of any sessions.
    pub fn ebay_publish(
        &self,
        session_id: Option<&str>,
        items: Option<Vec<i64>>,
        start: Option<&str>,
    ) -> Result<()> {
        self.ebay_ready()?;
        let start = start
            .filter(|s| !s.trim().is_empty())
            .map(|s| ebay::sync::start_of(s, chrono::Utc::now()).map_err(Error::msg))
            .transpose()?;
        let Some(session_id) = session_id else {
            return self.ebay_start_each(&items.unwrap_or_default(), |cards| Job::Publish {
                items: Some(cards),
                start,
            });
        };
        self.runner
            .ebay_start(session_id, Job::Publish { items, start })
            .map(|_| ())
    }

    /// Takes the cards off eBay: drafts are deleted, scheduled and live listings end. A session's cards, or
    /// without a session those of any.
    pub fn ebay_remove(&self, session_id: Option<&str>, ids: Vec<i64>) -> Result<()> {
        match session_id {
            Some(id) => self.runner.ebay_start(id, Job::Remove(ids)).map(|_| ()),
            None => self.ebay_start_each(&ids, Job::Remove),
        }
    }

    pub fn ebay_refresh(&self, session_id: &str, force: bool) -> Result<()> {
        if !self.settings.view().ebay_connected {
            return Err(Error::msg("connect your eBay account in Settings first"));
        }
        self.runner
            .ebay_start(session_id, Job::Refresh { force })
            .map(|_| ())
    }
}

/// Takes the cards off eBay: drafts are deleted, scheduled and live listings end.
#[tauri::command]
pub fn ebay_remove(state: S, session_id: Option<String>, item_ids: Vec<i64>) -> Result<()> {
    state.ebay_remove(session_id.as_deref(), item_ids)
}

/// The eBay jobs that run now, of every session (the Cards page shows them all).
#[tauri::command]
pub fn ebay_jobs(state: S) -> Vec<EbayProgress> {
    state.runner.ebay_running()
}

#[tauri::command]
pub fn ebay_cancel(state: S, session_id: String) {
    state.runner.ebay_cancel(&session_id);
}

/// The session's running eBay job, if any.
#[tauri::command]
pub fn ebay_job(state: S, session_id: String) -> Option<EbayProgress> {
    state.runner.ebay_job(&session_id)
}

/// A listing's address on the site it is on (`marketplace`; none = ebay.com).
#[tauri::command]
pub fn ebay_listing_url(state: S, listing_id: String, marketplace: Option<String>) -> String {
    ebay::listing_url(
        &state.settings.get().ebay,
        &listing_id,
        marketplace.as_deref().unwrap_or_default(),
    )
}

// ---- other marketplaces (files) -----------------------------------------------------------------

/// Stores the ImgBB API key that uploads pictures for the Whatnot export; empty clears it.
#[tauri::command]
pub fn set_imgbb_key(state: S, key: String) -> Result<SettingsView> {
    state.settings.set_secret(Secret::ImgbbKey, &key)?;
    Ok(state.settings.view())
}

/// How each identified card of a session would be exported for a marketplace.
#[tauri::command]
pub fn export_preview(
    state: S,
    session_id: String,
    format: Format,
) -> Result<Vec<ebay_listing::Preview>> {
    state.export_preview(&session_id, format)
}

impl AppState {
    pub fn export_preview(
        &self,
        session_id: &str,
        format: Format,
    ) -> Result<Vec<ebay_listing::Preview>> {
        let titles = self.runner.titles(session_id);
        self.db
            .items(session_id)?
            .iter()
            .filter(|i| i.status == ItemStatus::Done && i.sold.is_none())
            .map(|i| {
                // The grading record names the scale its condition is on, as the files read it; only a card
                // with a condition needs it.
                let grading = match i.condition {
                    Some(_) => self.db.item(i.id)?.grading,
                    None => None,
                };
                let grading = grading.as_ref();
                Ok(match format {
                    Format::Tcgplayer => tcgplayer::preview(i, grading),
                    Format::Whatnot => whatnot::preview(i, grading, &titles),
                    Format::Shopify => shopify::preview(i, grading, &titles),
                })
            })
            .collect()
    }
}

/// Writes the TCGplayer list of the chosen ungraded cards.
#[tauri::command]
pub fn export_tcgplayer(
    state: S,
    session_id: String,
    items: Vec<PricedItem>,
    condition: CardCondition,
    path: String,
) -> Result<tcgplayer::Export> {
    state.export_tcgplayer(&session_id, &items, condition, &path)
}

/// `export-progress` events for the UI's progress bar.
fn export_progress(app: &AppHandle, session_id: &str) -> impl Fn(usize, usize) {
    use tauri::Emitter;
    let app = app.clone();
    let session_id = session_id.to_string();
    move |done, total| {
        let _ = app.emit(
            "export-progress",
            serde_json::json!({"sessionId": session_id, "done": done, "total": total}),
        );
    }
}

/// Writes Whatnot's bulk listing CSV, uploading the pictures first; `export-progress` events tell how far.
#[tauri::command]
pub async fn export_whatnot(
    app: AppHandle,
    state: S<'_>,
    session_id: String,
    items: Vec<PricedItem>,
    options: whatnot::Options,
    path: String,
) -> Result<whatnot::Export> {
    let progress = export_progress(&app, &session_id);
    state
        .export_whatnot(&session_id, &items, &options, &path, progress)
        .await
}

/// Writes Shopify's product CSV (uploading the pictures first) or its inventory CSV; `export-progress` events tell
/// how far.
#[tauri::command]
pub async fn export_shopify(
    app: AppHandle,
    state: S<'_>,
    session_id: String,
    items: Vec<PricedItem>,
    options: shopify::Options,
    path: String,
) -> Result<shopify::Export> {
    let progress = export_progress(&app, &session_id);
    state
        .export_shopify(&session_id, &items, &options, &path, progress)
        .await
}

impl AppState {
    /// The session's cards among `items`, in session order.
    fn session_cards(&self, session_id: &str, items: &[PricedItem]) -> Result<Vec<PricedItem>> {
        if items.is_empty() {
            return Err(Error::msg("choose the cards to export"));
        }
        Ok(self
            .db
            .items(session_id)?
            .iter()
            .filter_map(|i| items.iter().find(|p| p.item_id == i.id).copied())
            .collect())
    }

    pub fn export_tcgplayer(
        &self,
        session_id: &str,
        items: &[PricedItem],
        condition: CardCondition,
        path: &str,
    ) -> Result<tcgplayer::Export> {
        let cards = self
            .session_cards(session_id, items)?
            .into_iter()
            .map(|p| Ok((self.db.item(p.item_id)?, p)))
            .collect::<Result<Vec<_>>>()?;
        let (text, export) = tcgplayer::csv(&cards, condition);
        market::write(std::path::Path::new(path), &text, true)?;
        Ok(export)
    }

    pub async fn export_whatnot(
        &self,
        session_id: &str,
        items: &[PricedItem],
        options: &whatnot::Options,
        path: &str,
        progress: impl Fn(usize, usize),
    ) -> Result<whatnot::Export> {
        let cards = self.session_cards(session_id, items)?;
        let cancel = self.export_started(session_id);
        let result = whatnot::export(&self.runner, &cards, options, &cancel, progress).await;
        self.runner.exports.lock().unwrap().remove(session_id);
        let (text, export) = result?;
        // No byte-order mark: Whatnot would read it as part of the first header.
        market::write(std::path::Path::new(path), &text, false)?;
        Ok(export)
    }

    pub async fn export_shopify(
        &self,
        session_id: &str,
        items: &[PricedItem],
        options: &shopify::Options,
        path: &str,
        progress: impl Fn(usize, usize),
    ) -> Result<shopify::Export> {
        let cards = self.session_cards(session_id, items)?;
        let cancel = self.export_started(session_id);
        let result = shopify::export(&self.runner, &cards, options, &cancel, progress).await;
        self.runner.exports.lock().unwrap().remove(session_id);
        let (text, export) = result?;
        // UTF-8 without a byte-order mark, as Shopify's importer expects.
        market::write(std::path::Path::new(path), &text, false)?;
        Ok(export)
    }

    /// A running export of the session, which `cancel_export` can stop.
    fn export_started(&self, session_id: &str) -> CancellationToken {
        let cancel = CancellationToken::new();
        self.runner
            .exports
            .lock()
            .unwrap()
            .insert(session_id.to_string(), cancel.clone());
        cancel
    }
}

#[tauri::command]
pub fn cancel_export(state: S, session_id: String) {
    if let Some(cancel) = state.runner.exports.lock().unwrap().get(&session_id) {
        cancel.cancel();
    }
}

// ---- remote (Cards Cloud) ----------------------------------------------------------------------

impl AppState {
    pub fn cards_cloud(&self) -> Result<CardsCloudApi> {
        Ok(CardsCloudApi::new(self.runner.client()?))
    }

    /// Deletes a session in Cards Cloud; local sessions linked to it keep their cards and forget the link.
    pub async fn delete_remote_session(&self, id: &str) -> Result<()> {
        match self.cards_cloud()?.delete(id).await {
            Err(e) if e.status() != Some(404) => return Err(e.into()),
            _ => {}
        }
        for local in self.db.unlink_remote(id)? {
            self.runner.emit_session(&local);
        }
        Ok(())
    }

    /// A Cards Cloud session with its summary.
    pub async fn remote_session(&self, id: &str) -> Result<Value> {
        let api = self.cards_cloud()?;
        let session = api.get(id).await?;
        let summary = api.summary(id).await.unwrap_or(Value::Null);
        Ok(serde_json::json!({"session": session, "summary": summary}))
    }
}

#[tauri::command]
pub async fn list_remote_sessions(
    state: S<'_>,
    page: u32,
    search: Option<String>,
) -> Result<Value> {
    Ok(state
        .cards_cloud()?
        .list_sessions(page.max(1), search.as_deref().unwrap_or_default())
        .await?)
}

#[tauri::command]
pub async fn rename_remote_session(state: S<'_>, id: String, name: String) -> Result<Value> {
    let name = valid_name(&name)?;
    Ok(state.cards_cloud()?.rename(&id, name).await?)
}

/// Deletes a session in Cards Cloud; local sessions linked to it keep their cards and forget the link.
#[tauri::command]
pub async fn delete_remote_session(state: S<'_>, id: String) -> Result<()> {
    state.delete_remote_session(&id).await
}

#[tauri::command]
pub async fn get_remote_session(state: S<'_>, id: String) -> Result<Value> {
    state.remote_session(&id).await
}

#[tauri::command]
pub async fn list_remote_items(state: S<'_>, session_id: String, page: u32) -> Result<Value> {
    Ok(state
        .cards_cloud()?
        .list_identifications(&session_id, page.max(1))
        .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_session_ids_are_read_from_links() {
        let id = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";
        assert_eq!(remote_session_id(id).as_deref(), Some(id));
        assert_eq!(
            remote_session_id(&format!(
                " https://app.example.com/cards-cloud/sessions/{id}?tab=1 "
            ))
            .as_deref(),
            Some(id)
        );
        assert_eq!(remote_session_id(&id.to_uppercase()).as_deref(), Some(id));
        assert_eq!(remote_session_id("not an id"), None);
    }

    /// A session can change what it does with its cards only while it has none.
    #[test]
    fn a_session_with_cards_keeps_its_kind() {
        let db = Db::memory().unwrap();
        let empty = db
            .create_session(&NewSession {
                name: "T".into(),
                source_kind: SourceKind::Folder,
                source_ref: "/cards".into(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap();
        let task = |task| SessionOptions {
            task,
            ..SessionOptions::default()
        };
        assert!(keeps_its_kind(&empty, &task(Task::Crop)).is_ok());
        db.insert_item(
            &empty.id,
            "/cards/a.jpg",
            None,
            &ItemImages::default(),
            None,
        )
        .unwrap();
        let with_cards = db.session(&empty.id).unwrap();
        assert!(keeps_its_kind(&with_cards, &task(Task::Identify)).is_ok());
        assert!(keeps_its_kind(&with_cards, &task(Task::Crop)).is_err());
        assert!(keeps_its_kind(&with_cards, &task(Task::Grade)).is_err());
    }

    /// The app without a Ximilar account, its files in `dir`.
    fn app(dir: &std::path::Path) -> AppState {
        let settings = Arc::new(SettingsStore::for_test(
            dir.join("settings.json"),
            Settings {
                api_base_url: "http://127.0.0.1:9".into(),
                ..Settings::default()
            },
            "",
        ));
        let db = Db::memory().unwrap();
        let runner = Runner::new(
            None,
            Arc::new(crate::runner::tests::Recorder::default()),
            db.clone(),
            settings.clone(),
            dir.join("data"),
        );
        AppState {
            db,
            settings,
            runner,
        }
    }

    fn session(state: &AppState, folder: &std::path::Path) -> Session {
        state
            .db
            .create_session(&NewSession {
                name: "Binder".into(),
                source_kind: SourceKind::Folder,
                source_ref: folder.to_string_lossy().into_owned(),
                id_mode: IdMode::Tcg,
                options: SessionOptions::default(),
            })
            .unwrap()
    }

    /// "Delete all data" takes the sessions, the cards and their files, and leaves the settings and the token;
    /// collections and boxes go only when asked, and a card with a listing on eBay is asked about first.
    #[tokio::test]
    async fn deleting_all_data_leaves_the_settings() {
        let dir = tempfile::tempdir().unwrap();
        let state = app(dir.path());
        let card = |session: &Session, name: &str| {
            let fields = CardFields {
                name: name.into(),
                ..Default::default()
            };
            let images = ItemImages::default();
            state
                .db
                .insert_imported(
                    &session.id,
                    "",
                    None,
                    &images,
                    "tcg",
                    &fields,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    "",
                )
                .unwrap()
        };
        // Two sessions with three cards, one of them in a collection and a box, each session with a file.
        let fill = || {
            let sessions = [session(&state, dir.path()), session(&state, dir.path())];
            let ids = [
                card(&sessions[0], "Pikachu"),
                card(&sessions[0], "Mew"),
                card(&sessions[1], "Eevee"),
            ];
            let sale = state
                .create_group(GroupKind::Collection, "For sale", "")
                .unwrap();
            let shelf = state
                .create_group(GroupKind::Location, "Box 1", "")
                .unwrap();
            for (kind, group) in [
                (GroupKind::Collection, sale.id),
                (GroupKind::Location, shelf.id),
            ] {
                state.group_items(kind, &ids[..1], Some(group)).unwrap();
            }
            for s in &sessions {
                let folder = state.runner.session_dir(&s.id);
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join("thumb.jpg"), b"a picture").unwrap();
            }
            (ids, sale.id, shelf.id)
        };
        let (ids, sale, shelf) = fill();
        let views = vec![
            SavedView {
                id: "v1".into(),
                name: "For sale in box 1".into(),
                query: CardQuery {
                    collection_id: Some(sale),
                    location_id: Some(shelf),
                    stock: "in_stock".into(),
                    ..Default::default()
                },
                ..Default::default()
            },
            SavedView {
                id: "v2".into(),
                name: "Nowhere".into(),
                query: CardQuery {
                    location_id: Some(NO_GROUP),
                    ..Default::default()
                },
                ..Default::default()
            },
        ];
        state
            .settings
            .remember(|settings| {
                settings.language = "de".into();
                settings.fallback_token = Some("the token".into());
                settings.card_views = views.clone();
            })
            .unwrap();
        let files = dir.path().join("data").join("sessions");
        let left = || {
            let inventory = state.db.inventory().unwrap();
            (
                state.db.sessions().unwrap().len(),
                state.db.card_count().unwrap(),
                inventory.collections.len() + inventory.locations.len(),
            )
        };

        // A listing on eBay that nothing here could end afterwards: nothing is deleted without a word on it.
        state
            .db
            .set_ebay_status(ids[1], EbayStatus::Draft, Some("offer-1"))
            .unwrap();
        let refused = state.delete_all_data(true, false).await.unwrap_err();
        assert!(refused
            .to_string()
            .contains("1 card(s) have a listing on eBay"));
        assert_eq!(left(), (2, 3, 2));
        assert!(files.join(&state.db.sessions().unwrap()[0].id).is_dir());

        // Without the collections and boxes: they stay, empty, and the views of them stay theirs. The Chat page's
        // conversations go with the sessions they were about.
        let chat = state
            .db
            .create_chat(
                "How many cards?",
                LlmService::Claude,
                "claude-test",
                &Value::Null,
            )
            .unwrap();
        let said = serde_json::json!({"text": "How many cards?"});
        state.db.add_chat_message(&chat.id, "user", &said).unwrap();
        let deleted = state.delete_all_data(false, true).await.unwrap();
        assert_eq!(
            deleted,
            DeletedData {
                sessions: 2,
                cards: 3,
                chats: 1
            }
        );
        assert!(state.db.chats().unwrap().is_empty());
        assert!(state.db.chat_messages(&chat.id).unwrap().is_empty());
        assert_eq!(left(), (0, 0, 2));
        assert!(!files.exists());
        let inventory = state.db.inventory().unwrap();
        assert_eq!(inventory.collections[0].cards, 0);
        assert_eq!(state.settings.get().card_views, views);

        // With them: nothing is left but the settings, and a view of a collection that is gone shows them all.
        fill();
        assert_eq!(left(), (2, 3, 2));
        state.delete_all_data(true, false).await.unwrap();
        assert_eq!(left(), (0, 0, 0));
        assert!(!files.exists());
        let settings = state.settings.get();
        assert_eq!(settings.language, "de");
        assert_eq!(state.settings.token().as_deref(), Some("the token"));
        let kept = &settings.card_views;
        assert_eq!(
            (kept[0].query.collection_id, kept[0].query.location_id),
            (None, None)
        );
        assert_eq!(kept[0].query.stock, "in_stock");
        assert_eq!(kept[1].query.location_id, Some(NO_GROUP));

        // Nothing there: nothing to do, and no error for the folder that is gone.
        let none = state.delete_all_data(true, false).await.unwrap();
        assert_eq!(
            none,
            DeletedData {
                sessions: 0,
                cards: 0,
                chats: 0
            }
        );
    }

    /// A card deleted while the local model compares doesn't end the comparison: it gets a row with the reason,
    /// and the run is forgotten (for `cancel_compare`) however it ends.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_comparison_outlives_a_deleted_card() {
        use image::{Rgb, RgbImage};
        let dir = tempfile::tempdir().unwrap();
        let state = app(dir.path());
        local::testing::install_fake(
            &state.runner.local,
            r#"{"name": "Pikachu", "year": "1999", "game": "pokemon", "card_number": "58/102", "set_code": ""}"#,
        );
        let cards = dir.path().join("cards");
        std::fs::create_dir_all(&cards).unwrap();
        let s = session(&state, &cards);
        let mut ids = Vec::new();
        for name in ["Pikachu", "Mew"] {
            let front = cards.join(format!("{name}.png"));
            RgbImage::from_pixel(630, 880, Rgb([240, 200, 20]))
                .save(&front)
                .unwrap();
            let id = state
                .db
                .insert_item(
                    &s.id,
                    &front.to_string_lossy(),
                    None,
                    &ItemImages::default(),
                    None,
                )
                .unwrap();
            state.db.claim_next(&s.id).unwrap();
            let card = CardFields {
                name: name.into(),
                card_number: "58/102".into(),
                ..Default::default()
            };
            state
                .db
                .save_recognition(
                    id,
                    "tcg",
                    &card,
                    Some("high"),
                    Some(0.2),
                    None,
                    None,
                    &Value::Null,
                    1,
                    ItemStatus::Done,
                )
                .unwrap();
            ids.push(id);
        }

        let report = state
            .compare_local(&s.id, "run-1", None, |done, total, _| {
                assert_eq!(total, 2);
                if done == 1 {
                    state.db.delete_items(&s.id, &[ids[1]]).unwrap();
                }
            })
            .await
            .unwrap();
        assert_eq!(report.cards, 2);
        assert_eq!(report.rows[0].error, None);
        assert!(report.rows[0].name_matches && report.rows[0].number_matches);
        assert_eq!(report.rows[1].item_id, ids[1]);
        assert_eq!(
            report.rows[1].error.as_deref(),
            Some("the card was deleted")
        );
        assert!(state.runner.local.comparing.lock().unwrap().is_empty());

        // A failed comparison is forgotten too.
        assert!(state
            .compare_local("no-such-session", "run-2", None, |_, _, _| {})
            .await
            .is_err());
        assert!(state.runner.local.comparing.lock().unwrap().is_empty());
    }

    /// A listing's own label (SKU) is one card's and stays while the card's listing is on eBay; its own
    /// description goes before the wording in Settings, and a dialog is shown either before it is saved.
    #[test]
    fn a_listings_label_and_description_are_its_own() {
        use crate::ebay::sites::site_of;

        let dir = tempfile::tempdir().unwrap();
        let state = app(dir.path());
        let binder = session(&state, dir.path());
        let card = |name: &str| {
            let fields = CardFields {
                name: name.into(),
                ..Default::default()
            };
            let images = ItemImages::default();
            state
                .db
                .insert_imported(
                    &binder.id, "", None, &images, "tcg", &fields, None, None, None, None, None,
                    None, None, "",
                )
                .unwrap()
        };
        let (a, b) = (card("Pikachu"), card("Mew"));
        let plan = |id: i64| state.db.item_summary(id).unwrap().listing_plan;
        // The label each listing is shown with.
        let shown = || -> Vec<String> {
            let listings = state.ebay_preview_cards(&[a, b]);
            listings.into_iter().map(|l| l.sku).collect()
        };
        let label = |item_id: i64, sku: &str| ListingEdit {
            item_id,
            sku: Some(sku.into()),
            ..Default::default()
        };

        assert!(state.plan_listings(&[label(a, "box 1")]).is_err());
        let twice = [label(a, "BOX1-001"), label(b, "box1-001")];
        assert!(state.plan_listings(&twice).is_err(), "one label, two cards");
        assert_eq!(plan(a).sku, "");
        let both = [label(a, " BOX1-001 "), label(b, "BOX1-002")];
        assert_eq!(state.plan_listings(&both).unwrap(), 2);
        assert_eq!((&*plan(a).sku, &*plan(b).sku), ("BOX1-001", "BOX1-002"));
        assert_eq!(shown(), ["BOX1-001", "BOX1-002"]);
        assert!(state.plan_listings(&[label(b, "box1-001")]).is_err());
        // The label a card's listing was made under is that card's too, whatever is asked for its next one.
        state.db.set_ebay_sku(a, "OLD-1").unwrap();
        assert!(state.plan_listings(&[label(b, "OLD-1")]).is_err());
        assert_eq!(shown()[0], "BOX1-001", "no listing: the next one's label");
        // On eBay a listing keeps its label.
        let us = site_of("EBAY_US");
        state.db.set_ebay_offer(a, "offer-a", 7.5, us).unwrap();
        assert!(state.plan_listings(&[label(a, "BOX1-009")]).is_err());
        assert_eq!(state.plan_listings(&[label(a, "BOX1-001")]).unwrap(), 0);
        assert_eq!(state.plan_listings(&[label(b, "")]).unwrap(), 1);
        assert_eq!(plan(b).sku, "");
        let labels = shown();
        assert_eq!(labels[0], "OLD-1", "the one eBay has it under");
        assert!(
            labels[1].starts_with("cl-"),
            "Cardloader's own: {}",
            labels[1]
        );

        let describe = |item_id: i64, text: &str| ListingEdit {
            item_id,
            description: Some(text.into()),
            ..Default::default()
        };
        assert!(state
            .plan_listings(&[describe(b, &"x".repeat(3001))])
            .is_err());
        state
            .plan_listings(&[describe(b, "  Only {name} \n")])
            .unwrap();
        assert_eq!(plan(b).description, "Only {name}");
        let said = |wording: Option<&str>, own: Option<&str>| {
            state.describe(Some(b), wording, own).unwrap().text
        };
        assert_eq!(said(None, None), "Only Mew");
        assert_eq!(said(Some("Every {name}"), None), "Only Mew");
        assert_eq!(said(Some("Every {name}"), Some("")), "Every Mew");
        assert_eq!(said(None, Some("Now {name}")), "Now Mew");
        let own = state.describe(Some(b), None, Some("")).unwrap();
        assert!(own.text.starts_with("Mew\n"), "{}", own.text);
        assert!(own
            .text
            .ends_with("The pictures show the card you will receive."));
        assert!(own.length > own.text.len() && own.limit == 4000);
        // Without a card it is the newest one's.
        assert_eq!(
            state
                .describe(None, Some("{name}!"), Some(""))
                .unwrap()
                .text,
            "Mew!"
        );
    }

    /// What is set for a listing is checked before any of it is kept, a price is in the currency of the site
    /// the card is (or would be) listed on, and a card that becomes another one loses the price asked for it.
    #[test]
    fn listing_plans_are_checked_and_kept() {
        use crate::ebay::sites::site_of;

        let dir = tempfile::tempdir().unwrap();
        let state = app(dir.path());
        let binder = session(&state, dir.path());
        let card = |name: &str| {
            let fields = CardFields {
                name: name.into(),
                ..Default::default()
            };
            let images = ItemImages::default();
            state
                .db
                .insert_imported(
                    &binder.id, "", None, &images, "tcg", &fields, None, None, None, None, None,
                    None, None, "",
                )
                .unwrap()
        };
        let (a, b) = (card("Pikachu"), card("Mew"));
        let plan = |id: i64| state.db.item_summary(id).unwrap().listing_plan;
        let edit = |item_id: i64| ListingEdit {
            item_id,
            ..Default::default()
        };

        let refused = [
            ListingEdit {
                price: Some(4.999),
                ..edit(a)
            },
            ListingEdit {
                condition: Some("mint".into()),
                ..edit(b)
            },
        ];
        assert!(state.plan_listings(&refused).is_err());
        assert_eq!(
            plan(a),
            ListingPlan::default(),
            "none is kept when one is refused"
        );
        let backwards = ListingEdit {
            accept_percent: Some(60.0),
            decline_percent: Some(80.0),
            ..edit(a)
        };
        assert!(state.plan_listings(&[backwards]).is_err());

        let asked = ListingEdit {
            price: Some(4.999),
            condition: Some("excellent".into()),
            condition_note: Some("  light  whitening on the back ".into()),
            best_offer: Some(true),
            decline_percent: Some(80.0),
            shipping_policy: Some("ship-2".into()),
            ..edit(a)
        };
        assert_eq!(state.plan_listings(&[asked.clone(), edit(b)]).unwrap(), 1);
        let kept = plan(a);
        assert_eq!((kept.price, &*kept.currency), (Some(5.0), "USD"));
        assert_eq!(kept.condition_note, "light whitening on the back");
        assert_eq!(
            (&*kept.shipping_policy, &*kept.shipping_site),
            ("ship-2", "EBAY_US")
        );
        assert_eq!(kept.offers_at(5.0), Some((None, Some(4.0))));
        assert_eq!(state.plan_listings(&[asked]).unwrap(), 0, "nothing new");
        let card = state.db.item_summary(a).unwrap();
        let us = site_of("EBAY_US");
        assert_eq!(ebay_listing::asking(&card, us), Some(5.0));
        assert_eq!(ebay_listing::asking(&card, site_of("EBAY_DE")), None);
        assert_eq!(ebay_listing::condition_of(&card), CardCondition::Excellent);
        let listed = &state.ebay_preview_cards(&[a])[0];
        assert_eq!(listed.ungraded.as_deref(), Some("excellent"));
        assert!(!listed.changed, "it isn't on eBay");

        // The price its offer has is no price of its own; one set to 0 neither.
        state.db.set_ebay_offer(a, "offer-a", 7.5, us).unwrap();
        // An offer of before fingerprints were kept: eBay is taken to have it as it reads at the start, and
        // what is changed from then on shows.
        let changed = || state.ebay_preview_cards(&[a])[0].changed;
        assert!(!changed(), "nothing says what eBay was sent");
        assert_eq!(state.baseline_listings().unwrap(), 1);
        assert_eq!(state.baseline_listings().unwrap(), 0, "once");
        assert!(!changed());
        let dearer = ListingEdit {
            price: Some(8.0),
            ..edit(a)
        };
        state.plan_listings(&[dearer]).unwrap();
        assert!(changed());
        let same = ListingEdit {
            price: Some(7.5),
            ..edit(a)
        };
        state.plan_listings(&[same]).unwrap();
        assert_eq!(plan(a).price, None);

        let none = ListingEdit {
            price: Some(0.0),
            ..edit(a)
        };
        assert_eq!(state.plan_listings(&[none]).unwrap(), 0);

        // The card's language and where it was made are codes of eBay's lists, sent in the site's words; what
        // eBay doesn't list is refused.
        for refused in [
            ListingEdit {
                language: Some("tlh".into()),
                ..edit(b)
            },
            ListingEdit {
                country: Some("Japan".into()),
                ..edit(b)
            },
            ListingEdit {
                vintage: Some("maybe".into()),
                ..edit(b)
            },
        ] {
            assert!(state.plan_listings(&[refused]).is_err());
        }
        let about = ListingEdit {
            language: Some("JA".into()),
            country: Some(" jp ".into()),
            autographed: Some("no".into()),
            vintage: Some("Yes".into()),
            ..edit(b)
        };
        assert_eq!(state.plan_listings(&[about]).unwrap(), 1);
        let kept = plan(b);
        assert_eq!((&*kept.language, &*kept.country), ("ja", "JP"));
        assert_eq!((kept.autographed, kept.vintage), (Some(false), Some(true)));
        let said = |name: &str| {
            let listed = state.ebay_preview_cards(&[b]).remove(0);
            let found = listed.specifics.into_iter().find(|s| s.name == name);
            found.map(|s| s.value)
        };
        assert_eq!(said("Language").as_deref(), Some("Japanese"));
        assert_eq!(said("Country of Origin").as_deref(), Some("Japan"));
        assert_eq!(said("Autographed").as_deref(), Some("No"));
        assert_eq!(said("Vintage").as_deref(), Some("Yes"));
        let unsaid = ListingEdit {
            language: Some(String::new()),
            autographed: Some(String::new()),
            ..edit(b)
        };
        assert_eq!(state.plan_listings(&[unsaid]).unwrap(), 1);
        assert_eq!((said("Language"), said("Autographed")), (None, None));
        assert_eq!(said("Vintage").as_deref(), Some("Yes"), "the rest stays");
    }

    /// Cards ticked on the Cards page are of several sessions, and an eBay job is a session's: each session gets
    /// a job with its own cards, and none starts while eBay is busy with one of them.
    #[tokio::test(flavor = "multi_thread")]
    async fn ebay_jobs_take_the_cards_of_several_sessions() {
        use crate::ebay::sites::US;
        use crate::settings::EbaySettings;
        use std::time::{Duration, Instant};
        use wiremock::matchers::{any, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        // An eBay that takes its time over everything but the login.
        let ebay = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/identity/v1/oauth2/token"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    serde_json::json!({"access_token": "access", "expires_in": 7200}),
                ),
            )
            .mount(&ebay)
            .await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(204).set_delay(Duration::from_millis(400)))
            .mount(&ebay)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let state = app(dir.path());
        state
            .settings
            .remember(|s| {
                s.ebay = EbaySettings {
                    app_id: "Demo-App".into(),
                    ru_name: "Demo-RuName".into(),
                    api_base: ebay.uri(),
                    ..EbaySettings::default()
                }
            })
            .unwrap();
        state.settings.set_secret(Secret::EbayCert, "cert").unwrap();
        state
            .settings
            .set_secret(Secret::EbayRefresh, "refresh")
            .unwrap();

        let (binder, shoebox) = (session(&state, dir.path()), session(&state, dir.path()));
        let card = |s: &Session, name: &str| {
            let fields = CardFields {
                name: name.into(),
                ..Default::default()
            };
            let images = ItemImages::default();
            let id = state
                .db
                .insert_imported(
                    &s.id, "", None, &images, "tcg", &fields, None, None, None, None, None, None,
                    None, "",
                )
                .unwrap();
            state
                .db
                .set_ebay_offer(id, &format!("offer-{id}"), 5.0, US)
                .unwrap();
            id
        };
        let [a1, a2] = ["Pikachu", "Mew"].map(|name| card(&binder, name));
        let [b1, b2] = ["Eevee", "Ditto"].map(|name| card(&shoebox, name));
        let on_ebay = |id: i64| state.db.item_summary(id).unwrap().ebay.is_some();
        let wait = || async {
            let started = Instant::now();
            while !state.runner.ebay_running().is_empty() {
                assert!(started.elapsed() < Duration::from_secs(20));
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };

        state.ebay_remove(Some(&shoebox.id), vec![b1]).unwrap();
        let refused = state.ebay_remove(None, vec![a1, b2, a2]).unwrap_err();
        assert_eq!(
            refused.to_string(),
            "session \"Binder\": eBay is still busy with this session"
        );
        assert!(
            state.runner.ebay_job(&binder.id).is_none(),
            "the other session's job didn't start either"
        );
        wait().await;
        assert!(!on_ebay(b1) && on_ebay(a1) && on_ebay(b2) && on_ebay(a2));

        state.ebay_remove(None, vec![a1, b2, a2]).unwrap();
        let jobs = state.runner.ebay_running();
        assert_eq!(jobs.len(), 2, "one job for each session");
        wait().await;
        assert!(!on_ebay(a1) && !on_ebay(a2) && !on_ebay(b2));
        assert!(state.ebay_remove(None, vec![9999]).is_err(), "no such card");
    }

    /// Cardmarket's "Light Played" is Moderately Played: the export dialog's preview says what the file gets.
    #[tokio::test(flavor = "multi_thread")]
    async fn export_previews_read_the_condition_as_the_files_do() {
        let dir = tempfile::tempdir().unwrap();
        let state = app(dir.path());
        let s = session(&state, dir.path());
        let card = CardFields {
            name: "Pikachu".into(),
            full_name: "Pikachu 58/102".into(),
            set_name: "Base Set".into(),
            card_number: "58/102".into(),
            subcategory: "Pokemon".into(),
            ..Default::default()
        };
        let grading = serde_json::json!({"endpoint": "condition", "response": {"records": [{"_objects": [
            {"name": "Card", "Condition": [{"label": "Light Played", "mode": "cardmarket"}]}]}]}});
        let id = state
            .db
            .insert_imported(
                &s.id,
                "",
                None,
                &ItemImages::default(),
                "tcg",
                &card,
                None,
                None,
                Some(2.0),
                None,
                None,
                Some("Light Played"),
                Some(&grading),
                "",
            )
            .unwrap();
        for format in [Format::Tcgplayer, Format::Whatnot, Format::Shopify] {
            let previews = state.export_preview(&s.id, format).unwrap();
            assert_eq!(
                previews[0].condition.as_deref(),
                Some("Moderately Played (from grading)"),
                "{format:?}"
            );
        }

        let priced = [PricedItem {
            item_id: id,
            price: 2.0,
        }];
        let file = dir.path().join("export.csv");
        let path = file.to_string_lossy();
        state
            .export_tcgplayer(&s.id, &priced, CardCondition::NearMint, &path)
            .unwrap();
        let tcgplayer = std::fs::read_to_string(&file).unwrap();
        assert!(tcgplayer.contains(",Moderately Played,"), "{tcgplayer}");
        let options = whatnot::Options {
            listing_type: whatnot::ListingType::BuyItNow,
            shipping_profile: "Standard".into(),
            offerable: false,
            condition: CardCondition::NearMint,
            upload_images: false,
        };
        state
            .export_whatnot(&s.id, &priced, &options, &path, |_, _| {})
            .await
            .unwrap();
        let whatnot = std::fs::read_to_string(&file).unwrap();
        assert!(
            whatnot.contains(",Moderately Played,") && !whatnot.contains("Light Played"),
            "{whatnot}"
        );
        let options = shopify::Options {
            file: shopify::FileKind::Products,
            grouping: shopify::Grouping::ByCard,
            condition: CardCondition::NearMint,
            active: false,
            upload_images: false,
            location: String::new(),
        };
        state
            .export_shopify(&s.id, &priced, &options, &path, |_, _| {})
            .await
            .unwrap();
        let shopify = std::fs::read_to_string(&file).unwrap();
        assert!(
            shopify.contains("Moderately Played") && !shopify.contains("Lightly Played"),
            "{shopify}"
        );
    }
}
