//! Everything the UI can call. Errors reach the UI as strings.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, State};

use crate::backup;
use crate::db::Db;
use crate::ebay::listing::{self as ebay_listing, CardCondition};
use crate::ebay::sites::site_of;
use crate::ebay::sync::{DraftItem, EbayProgress, Job};
use crate::ebay::title;
use crate::ebay::{self, EbaySetup};
use crate::error::{Error, Result};
use crate::export;
use crate::local::compare::{self, CompareReport, CompareRow};
use crate::local::{self, ModelStatus};
use crate::market::{self, shopify, tcgplayer, whatnot, Format, PricedItem};
use crate::mcp::claude_desktop::{self, ClaudeDesktop};
use crate::mcp::{McpServer, McpStatus};
use crate::model::*;
use crate::runner::Runner;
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
                let engine = add.grade_engine.unwrap_or(options.grade_engine());
                if engine == Engine::Agent {
                    return Err(Error::msg(
                        "an AI agent doesn't grade cards: grade with Ximilar or the local model",
                    ));
                }
                options.grading = mode;
                options.grade_engine = Some(engine);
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

/// Keeps the columns the Cards page's table shows (`None` = the usual ones again) and returns them. Nothing else
/// of the settings changes.
#[tauri::command]
pub fn save_card_columns(state: S, columns: Option<Vec<String>>) -> Result<Option<Vec<String>>> {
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
        .remember(|settings| settings.card_columns = kept.clone())?;
    Ok(kept)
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
                    && i.confidence.as_deref() != Some(local::identify::LOCAL_CONFIDENCE)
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

/// Creates (or updates) unpublished offers for the cards at the given prices.
#[tauri::command]
pub fn ebay_create_drafts(
    state: S,
    session_id: String,
    items: Vec<DraftItem>,
    condition: CardCondition,
) -> Result<()> {
    state.ebay_create_drafts(&session_id, items, condition)
}

/// Publishes the session's drafts (or the given cards'): they go live on eBay, now or at `start`.
#[tauri::command]
pub fn ebay_publish(
    state: S,
    session_id: String,
    item_ids: Option<Vec<i64>>,
    start: Option<String>,
) -> Result<()> {
    state.ebay_publish(&session_id, item_ids, start.as_deref())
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

    /// How each card would be listed on the selling site, priced in its currency.
    pub fn ebay_preview(&self, session_id: &str) -> Result<Vec<ebay_listing::Preview>> {
        let titles = self.runner.titles(session_id);
        let site = site_of(&self.settings.get().ebay.marketplace);
        Ok(self
            .db
            .items(session_id)?
            .iter()
            .filter(|i| i.status == ItemStatus::Done && i.sold.is_none())
            .map(|i| ebay_listing::preview(i, &titles, site))
            .collect())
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

    pub fn ebay_create_drafts(
        &self,
        session_id: &str,
        items: Vec<DraftItem>,
        condition: CardCondition,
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
        self.runner
            .ebay_start(session_id, Job::Drafts { items, condition })
            .map(|_| ())
    }

    /// Publishes drafts: live at once, or at `start` (RFC 3339), until which eBay keeps them from buyers. With
    /// a start, the cards named that are scheduled already are moved to it.
    pub fn ebay_publish(
        &self,
        session_id: &str,
        items: Option<Vec<i64>>,
        start: Option<&str>,
    ) -> Result<()> {
        self.ebay_ready()?;
        let start = start
            .filter(|s| !s.trim().is_empty())
            .map(|s| ebay::sync::start_of(s, chrono::Utc::now()).map_err(Error::msg))
            .transpose()?;
        self.runner
            .ebay_start(session_id, Job::Publish { items, start })
            .map(|_| ())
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
pub fn ebay_remove(state: S, session_id: String, item_ids: Vec<i64>) -> Result<()> {
    state
        .runner
        .ebay_start(&session_id, Job::Remove(item_ids))?;
    Ok(())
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

#[tauri::command]
pub fn ebay_listing_url(state: S, listing_id: String) -> String {
    ebay::listing_url(&state.settings.get().ebay, &listing_id)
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
