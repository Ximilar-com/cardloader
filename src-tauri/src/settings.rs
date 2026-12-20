//! App settings: a JSON file in the app config dir; secrets (the API token, the eBay Cert ID and eBay
//! login) live in the OS keychain (falling back to the settings file where no keychain is available, e.g. a
//! bare Linux box).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::model::{
    known_llm_service, CropFormat, Engine, GradingMode, IdMode, LlmService, Pairing, SavedView,
    ScanSettings, SourceKind, Task, TitleTemplate,
};

pub const DEFAULT_API_BASE: &str = "https://api.ximilar.com";
/// Recognition requests in flight at once (Settings → Parallel requests).
pub const MAX_CONCURRENCY: u32 = 3;
const KEYRING_SERVICE: &str = "com.ximilar.cardloader";
/// What is kept in the keychain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Secret {
    /// The Ximilar API token.
    ApiToken,
    /// The client secret of the user's eBay keyset.
    EbayCert,
    /// The eBay refresh token: the seller's connected account.
    EbayRefresh,
    /// The ImgBB API key: pictures for exports that link to them (Whatnot).
    ImgbbKey,
    /// What AI agents send to the MCP server (`Authorization: Bearer …`).
    McpToken,
    /// The user's API key of an LLM service.
    LlmKey(LlmService),
}

impl Secret {
    fn keyring_user(self) -> &'static str {
        match self {
            Secret::ApiToken => "ximilar-api-token",
            Secret::EbayCert => "ebay-cert-id",
            Secret::EbayRefresh => "ebay-refresh-token",
            Secret::ImgbbKey => "imgbb-api-key",
            Secret::McpToken => "mcp-token",
            Secret::LlmKey(LlmService::OpenAi) => "openai-api-key",
            Secret::LlmKey(LlmService::Claude) => "claude-api-key",
            Secret::LlmKey(LlmService::OpenRouter) => "openrouter-api-key",
        }
    }
}

/// macOS lets only the program that stored a keychain item read it without asking, and every dev build is a new
/// unsigned program: "Always Allow" would never stick. Dev builds on macOS keep the token in the settings file.
const USE_KEYCHAIN: bool = !(cfg!(debug_assertions) && cfg!(target_os = "macos"));

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub api_base_url: String,
    /// Workspace id sent as `?workspace=` to Cards Cloud; none = the token's default workspace.
    pub workspace: Option<String>,
    pub default_folder: Option<String>,
    /// The folder sessions last saved cropped pictures to: the next one starts there.
    pub default_crop_folder: Option<String>,
    /// New sessions that identify or grade also save the cards cropped.
    pub default_save_crops: bool,
    /// The file type sessions last saved cropped pictures as.
    pub default_crop_format: CropFormat,
    pub default_scanner: Option<String>,
    pub scan: ScanSettings,
    /// What new sessions do: identify the cards, or only grade them, read their condition or crop them.
    pub default_task: Task,
    pub default_id_mode: IdMode,
    pub default_grading: GradingMode,
    pub default_pairing: Pairing,
    /// The game (TCG) new sessions start with; empty = any.
    pub default_subcategory: String,
    /// The condition scale of new sessions: tcgplayer, cardmarket, ebay_tcg, ebay_sport (and ximilar, for
    /// the API only). See `local::grade::SCALES`.
    pub default_condition_mode: String,
    /// How the user brings in cards, the main one first: what "New session" opens.
    pub default_sources: Vec<SourceKind>,
    /// The first-run setup was finished or skipped.
    pub setup_done: bool,
    /// The app's language ("en", "ja", …); anything unknown reads as English.
    pub language: String,
    /// Light or dark: "" = as the computer is, "light", "dark" (`window_theme`; `src/lib/theme.ts`). A plain
    /// string, so that a value of a newer version parses.
    pub theme: String,
    pub price_stats: bool,
    pub concurrency: u32,
    pub sync_by_default: bool,
    /// What identifies cards in new sessions.
    pub engine: Engine,
    pub local_model: String,
    /// Where local models run: "" = the best GPU there is (else the CPU), "cpu", or a GPU's llama.cpp name
    /// ("Vulkan1"). See `local::Device`.
    pub local_device: String,
    /// The LLM services asked over their APIs (the keys are secrets).
    pub llm: LlmSettings,
    pub ebay: EbaySettings,
    /// The user's listing title templates, the first that fits a card first; none = the built-in titles. Not
    /// eBay's alone: Whatnot and Shopify take the same title.
    pub titles: Vec<TitleTemplate>,
    /// The CSV export's columns as last chosen, in order; none = all of them (`export::columns`).
    pub csv_columns: Vec<crate::export::CsvColumn>,
    /// The CSV export's headers the user wrote for columns ("name" → "primary name").
    pub csv_headers: crate::export::Headers,
    /// The folder a session's CSV was last exported to: the next export starts there.
    pub csv_folder: Option<String>,
    /// Searches of the Cards page the user named, to come back to.
    pub card_views: Vec<SavedView>,
    /// The columns the Cards page's table shows, as the UI names them (`CARD_COLUMNS` in `SessionTable.tsx`);
    /// `None` = the usual ones. Plain names: a column of a newer version must parse.
    pub card_columns: Option<Vec<String>>,
    /// The same for the page's other table, the cards as their eBay listings (`USUAL_COLUMNS.listings`).
    pub listing_columns: Option<Vec<String>>,
    /// The widths the user dragged a table's columns to, in pixels, by table (`cards`, `listings`, `session`)
    /// and column as the UI names them; a column without one is as wide as the table makes it.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub column_widths: BTreeMap<String, BTreeMap<String, u32>>,
    /// AI agents driving the app over MCP.
    pub mcp: McpSettings,
    /// The Chat page.
    pub chat: ChatSettings,
    /// Replaces ImgBB's API host (tests); empty = ImgBB.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub image_host_base: String,
    /// Only used when the OS keychain is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_token: Option<String>,
    /// The other secrets, by keyring name, when the OS keychain is unavailable.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fallback_secrets: BTreeMap<String, String>,
}

/// The user's eBay developer keyset (the Cert ID is a secret) and what their listings use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EbaySettings {
    pub sandbox: bool,
    /// The keyset's App ID (client id).
    pub app_id: String,
    /// The keyset's RuName ("eBay Redirect URL name").
    pub ru_name: String,
    /// Replaces eBay's hosts (tests); empty = eBay.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub api_base: String,
    /// The site cards are listed on (`sites::SITES`). Business policies belong to one site, so choosing another
    /// asks for its policies again.
    pub marketplace: String,
    /// The site card prices are searched on (`sites::SITES`), unless a search names another.
    pub search_marketplace: String,
    pub fulfillment_policy_id: String,
    pub payment_policy_id: String,
    pub return_policy_id: String,
    /// The inventory location (`merchantLocationKey`) items ship from.
    pub location_key: String,
    /// The seller's own wording of every listing's description (`listing::described`: plain text with
    /// `{parts}`, `{details}` for Cardloader's own). Empty: Cardloader's description alone.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The connected seller, set when connecting.
    pub username: Option<String>,
}

impl Default for EbaySettings {
    fn default() -> Self {
        EbaySettings {
            sandbox: false,
            app_id: String::new(),
            ru_name: String::new(),
            api_base: String::new(),
            marketplace: "EBAY_US".into(),
            search_marketplace: "EBAY_US".into(),
            fulfillment_policy_id: String::new(),
            payment_policy_id: String::new(),
            return_policy_id: String::new(),
            location_key: String::new(),
            description: String::new(),
            username: None,
        }
    }
}

/// The LLM services that can identify, grade and crop cards: the one new sessions start with, and each one's model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LlmSettings {
    #[serde(deserialize_with = "known_llm_service")]
    pub service: LlmService,
    pub openai_model: String,
    pub claude_model: String,
    pub openrouter_model: String,
    /// Replaces the services' hosts in tests. Never read from a file: the keys would go wherever it says.
    #[serde(skip)]
    pub api_base: String,
}

impl Default for LlmSettings {
    fn default() -> Self {
        LlmSettings {
            service: LlmService::default(),
            openai_model: "gpt-6.2-sol".into(),
            claude_model: "claude-opus-5-5".into(),
            openrouter_model: "google/gemini-3.8-flash".into(),
            api_base: String::new(),
        }
    }
}

impl LlmSettings {
    /// The model a service is asked with unless a session names another.
    pub fn model(&self, service: LlmService) -> &str {
        match service {
            LlmService::OpenAi => &self.openai_model,
            LlmService::Claude => &self.claude_model,
            LlmService::OpenRouter => &self.openrouter_model,
        }
    }

    /// Trimmed; an emptied model is the one Cardloader starts with.
    fn normalized(self) -> Self {
        let start = LlmSettings::default();
        let or = |model: String, start: String| match model.trim() {
            "" => start,
            model => model.to_string(),
        };
        LlmSettings {
            openai_model: or(self.openai_model, start.openai_model),
            claude_model: or(self.claude_model, start.claude_model),
            openrouter_model: or(self.openrouter_model, start.openrouter_model),
            ..self
        }
    }
}

/// The MCP server on localhost and what agents may do through it; reading is always allowed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct McpSettings {
    pub enabled: bool,
    pub port: u16,
    /// Create, run and stop sessions; identify, accept, pick, edit, retry and turn cards; search eBay's listings
    /// (with the user's keyset); sync; CSV exports.
    pub allow_run: bool,
    /// Delete cards and sessions (also in Cards Cloud).
    pub allow_delete: bool,
    /// eBay drafts and listings, Whatnot and Shopify exports (which upload pictures).
    pub allow_market: bool,
    /// Change the defaults of new sessions.
    pub allow_settings: bool,
    /// Search the web while identifying or pricing cards (slower, costs the agent more, more precise); off, an
    /// agent reads a card from its pictures alone. Cardloader can't stop an agent's own tools: it tells the agent
    /// with every card it hands over (`next_cards_to_identify`, `next_cards_to_price`).
    pub allow_web: bool,
    /// The user's own instructions for agents, given with every batch of cards an agent identifies, prices or
    /// crops, in every session (a session can add its own: `SessionOptions::agent_instructions`).
    pub instructions: String,
}

/// The Chat page (`crate::chat`): what its assistant may change without asking, and the model chosen last. Plain
/// strings: a value of a newer version must parse.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatSettings {
    /// "run": the tools of the "Run & review" group run without asking (sessions, review, edits, exports).
    /// Anything else, "ask": every change waits for the user's yes. Marketplaces, deleting and the defaults ask
    /// in both.
    pub mode: String,
    /// The LLM service the last conversation was begun with; "" = the one of Settings › LLM services.
    pub service: String,
    /// The model typed for it; "" = the one Settings has for the service.
    pub model: String,
}

impl ChatSettings {
    pub const RUN: &'static str = "run";
    pub const ASK: &'static str = "ask";

    /// Whether the "Run & review" tools run without asking.
    pub fn runs(&self) -> bool {
        self.mode == Self::RUN
    }
}

pub const DEFAULT_MCP_PORT: u16 = 47821;

impl Default for McpSettings {
    fn default() -> Self {
        McpSettings {
            enabled: false,
            port: DEFAULT_MCP_PORT,
            allow_run: true,
            allow_delete: false,
            allow_market: false,
            allow_settings: false,
            allow_web: false,
            instructions: String::new(),
        }
    }
}

impl EbaySettings {
    /// The keyset or account the connection belongs to changed: the eBay login no longer applies.
    fn other_account(&self, other: &EbaySettings) -> bool {
        self.sandbox != other.sandbox
            || self.app_id != other.app_id
            || self.api_base != other.api_base
    }
}

/// The look of the windows' own parts (title bar, menus, dialogs) for `settings.theme`: `None` follows the
/// computer's. The pages are styled by the UI (`src/lib/theme.ts`).
pub fn window_theme(theme: &str) -> Option<tauri::Theme> {
    match theme {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            api_base_url: DEFAULT_API_BASE.into(),
            workspace: None,
            default_folder: None,
            default_crop_folder: None,
            default_save_crops: false,
            default_crop_format: CropFormat::Jpeg,
            default_scanner: None,
            scan: ScanSettings::default(),
            default_task: Task::Identify,
            default_id_mode: IdMode::Auto,
            default_grading: GradingMode::Off,
            default_pairing: Pairing::Single,
            default_subcategory: String::new(),
            default_condition_mode: "ebay_tcg".into(),
            default_sources: vec![SourceKind::Folder],
            setup_done: false,
            language: "en".into(),
            theme: String::new(),
            price_stats: true,
            concurrency: MAX_CONCURRENCY,
            sync_by_default: false,
            engine: Engine::Ximilar,
            local_model: crate::local::catalog::DEFAULT_MODEL.into(),
            local_device: String::new(),
            llm: LlmSettings::default(),
            ebay: EbaySettings::default(),
            titles: Vec::new(),
            csv_columns: Vec::new(),
            csv_headers: Default::default(),
            csv_folder: None,
            card_views: Vec::new(),
            card_columns: None,
            listing_columns: None,
            column_widths: BTreeMap::new(),
            mcp: McpSettings::default(),
            chat: ChatSettings::default(),
            image_host_base: String::new(),
            fallback_token: None,
            fallback_secrets: BTreeMap::new(),
        }
    }
}

/// What the UI sees: the settings without the token, plus where the token is kept.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    #[serde(flatten)]
    pub settings: Settings,
    pub token_set: bool,
    pub token_storage: Option<String>,
    pub ebay_cert_set: bool,
    pub ebay_connected: bool,
    pub imgbb_key_set: bool,
    /// The LLM services there is an API key for.
    pub llm_keys: Vec<LlmService>,
    /// eBay listings can be searched: a keyset (App ID and Cert ID) or `EBAY_APP_ID`.
    pub ebay_search: bool,
}

pub struct SettingsStore {
    path: PathBuf,
    settings: Mutex<Settings>,
    /// Keychain secrets once read (absent = not read yet). Each keychain read can make macOS ask for the
    /// login password, so each is read once per launch, not on every API call.
    keychain: Mutex<HashMap<Secret, Option<String>>>,
}

impl SettingsStore {
    pub fn load(path: PathBuf) -> Self {
        let mut settings: Settings = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        // Files saved when more were allowed.
        settings.concurrency = settings.concurrency.clamp(1, MAX_CONCURRENCY);
        SettingsStore {
            path,
            settings: Mutex::new(settings),
            keychain: Mutex::new(HashMap::new()),
        }
    }

    #[cfg(test)]
    pub fn for_test(path: PathBuf, settings: Settings, token: &str) -> Self {
        let settings = Settings {
            fallback_token: Some(token.into()),
            ..settings
        };
        SettingsStore {
            path,
            settings: Mutex::new(settings),
            keychain: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    /// The settings file, in the app's config folder.
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn view(&self) -> SettingsView {
        let mut settings = self.get();
        let storage = if self.keychain_secret(Secret::ApiToken).is_some() {
            Some("keychain".to_string())
        } else if settings.fallback_token.is_some() {
            Some(if USE_KEYCHAIN { "file" } else { "dev" }.to_string())
        } else {
            None
        };
        settings.fallback_token = None;
        settings.fallback_secrets.clear();
        SettingsView {
            settings,
            token_set: storage.is_some(),
            token_storage: storage,
            ebay_cert_set: self.secret(Secret::EbayCert).is_some(),
            ebay_connected: self.secret(Secret::EbayRefresh).is_some(),
            imgbb_key_set: self.secret(Secret::ImgbbKey).is_some(),
            llm_keys: LlmService::ALL
                .into_iter()
                .filter(|s| self.secret(Secret::LlmKey(*s)).is_some())
                .collect(),
            ebay_search: crate::ebay::browse::available(self),
        }
    }

    /// Replaces everything but the secrets and the eBay connection. A changed eBay keyset or environment
    /// disconnects eBay; another selling site drops the policies, which were the other site's, unless new ones
    /// come with it.
    pub fn update(&self, mut new: Settings) -> Result<()> {
        let mut guard = self.settings.lock().unwrap();
        new.fallback_token = guard.fallback_token.clone();
        new.fallback_secrets = guard.fallback_secrets.clone();
        new.concurrency = new.concurrency.clamp(1, MAX_CONCURRENCY);
        new.api_base_url = normalize_base(&new.api_base_url);
        new.workspace = new
            .workspace
            .filter(|w| !w.trim().is_empty())
            .map(|w| w.trim().to_string());
        new.ebay.app_id = new.ebay.app_id.trim().to_string();
        new.ebay.ru_name = new.ebay.ru_name.trim().to_string();
        new.ebay.api_base = new.ebay.api_base.trim().trim_end_matches('/').to_string();
        new.ebay.description = crate::ebay::listing::own_description(&new.ebay.description);
        new.llm = new.llm.normalized();
        // Not the UI's to know: it would come back empty.
        new.llm.api_base = guard.llm.api_base.clone();
        new.titles = crate::ebay::title::normalized(new.titles);
        let disconnect = guard.ebay.other_account(&new.ebay);
        new.ebay.username = if disconnect {
            None
        } else {
            guard.ebay.username.clone()
        };
        let old = &guard.ebay;
        let same_policies = new.ebay.fulfillment_policy_id == old.fulfillment_policy_id
            && new.ebay.payment_policy_id == old.payment_policy_id
            && new.ebay.return_policy_id == old.return_policy_id;
        if disconnect || (new.ebay.marketplace != old.marketplace && same_policies) {
            new.ebay.fulfillment_policy_id.clear();
            new.ebay.payment_policy_id.clear();
            new.ebay.return_policy_id.clear();
        }
        if disconnect {
            new.ebay.location_key.clear();
        }
        *guard = new;
        if disconnect {
            self.store_secret(&mut guard, Secret::EbayRefresh, "")?;
        }
        save(&self.path, &guard)
    }

    /// Changes what `f` changes and keeps the rest: a choice remembered for next time (the CSV export's), not the
    /// user's Settings page.
    pub fn remember(&self, f: impl FnOnce(&mut Settings)) -> Result<()> {
        let mut guard = self.settings.lock().unwrap();
        f(&mut guard);
        save(&self.path, &guard)
    }

    /// Changes only the eBay settings (the connection and listing setup), keeping everything else.
    pub fn update_ebay(&self, f: impl FnOnce(&mut EbaySettings)) -> Result<()> {
        let mut guard = self.settings.lock().unwrap();
        f(&mut guard.ebay);
        save(&self.path, &guard)
    }

    pub fn token(&self) -> Option<String> {
        self.secret(Secret::ApiToken)
    }

    pub fn secret(&self, secret: Secret) -> Option<String> {
        if cfg!(test) {
            return self.fallback(&self.get(), secret);
        }
        self.keychain_secret(secret)
            .or_else(|| self.fallback(&self.get(), secret))
    }

    fn fallback(&self, settings: &Settings, secret: Secret) -> Option<String> {
        match secret {
            Secret::ApiToken => settings.fallback_token.clone(),
            _ => settings
                .fallback_secrets
                .get(secret.keyring_user())
                .cloned(),
        }
    }

    fn keychain_secret(&self, secret: Secret) -> Option<String> {
        if !USE_KEYCHAIN || cfg!(test) {
            return None;
        }
        self.keychain
            .lock()
            .unwrap()
            .entry(secret)
            .or_insert_with(|| read_keychain(secret))
            .clone()
    }

    /// Stores the token in the keychain, or in the settings file when there is none. Empty clears it.
    pub fn set_token(&self, token: &str) -> Result<String> {
        self.set_secret(Secret::ApiToken, token)
    }

    /// Stores a secret in the keychain, or in the settings file when there is none; returns where. Empty
    /// clears it.
    pub fn set_secret(&self, secret: Secret, value: &str) -> Result<String> {
        let mut guard = self.settings.lock().unwrap();
        let storage = self.store_secret(&mut guard, secret, value)?;
        save(&self.path, &guard)?;
        Ok(storage)
    }

    fn store_secret(&self, settings: &mut Settings, secret: Secret, value: &str) -> Result<String> {
        let value = value.trim();
        let set_fallback = |settings: &mut Settings, value: Option<String>| match secret {
            Secret::ApiToken => settings.fallback_token = value,
            _ => {
                let key = secret.keyring_user().to_string();
                match value {
                    Some(v) => settings.fallback_secrets.insert(key, v),
                    None => settings.fallback_secrets.remove(&key),
                };
            }
        };
        let use_keychain = USE_KEYCHAIN && !cfg!(test);
        if value.is_empty() {
            if use_keychain {
                if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, secret.keyring_user()) {
                    let _ = entry.delete_credential();
                }
            }
            set_fallback(settings, None);
            self.keychain.lock().unwrap().insert(secret, None);
            return Ok("cleared".into());
        }
        if !use_keychain {
            set_fallback(settings, Some(value.to_string()));
            return Ok("dev".into());
        }
        let stored = keyring::Entry::new(KEYRING_SERVICE, secret.keyring_user())
            .and_then(|entry| entry.set_password(value))
            .is_ok()
            && read_keychain(secret).as_deref() == Some(value);
        self.keychain
            .lock()
            .unwrap()
            .insert(secret, stored.then(|| value.to_string()));
        if stored {
            set_fallback(settings, None);
            Ok("keychain".into())
        } else {
            tracing::warn!("OS keychain unavailable; storing a secret in the settings file");
            set_fallback(settings, Some(value.to_string()));
            Ok("file".into())
        }
    }
}

fn read_keychain(secret: Secret) -> Option<String> {
    keyring::Entry::new(KEYRING_SERVICE, secret.keyring_user())
        .ok()?
        .get_password()
        .ok()
        .filter(|t| !t.is_empty())
}

fn normalize_base(url: &str) -> String {
    let url = url.trim().trim_end_matches('/');
    if url.is_empty() {
        DEFAULT_API_BASE.into()
    } else {
        url.into()
    }
}

fn save(path: &Path, settings: &Settings) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(settings)?)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_theme_is_the_computers_unless_chosen() {
        // Settings from before there was a choice, and a value a newer version might write.
        let old: Settings = serde_json::from_str(r#"{"language": "de"}"#).unwrap();
        assert_eq!(old.theme, "");
        let newer: Settings = serde_json::from_str(r#"{"theme": "sepia"}"#).unwrap();
        assert_eq!(newer.theme, "sepia");
        assert_eq!(window_theme(&old.theme), None);
        assert_eq!(window_theme(&newer.theme), None);
        assert_eq!(window_theme("light"), Some(tauri::Theme::Light));
        assert_eq!(window_theme("dark"), Some(tauri::Theme::Dark));
    }

    #[test]
    fn missing_fields_take_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"concurrency": 2}"#).unwrap();
        assert_eq!(settings.concurrency, 2);
        assert_eq!(Settings::default().concurrency, MAX_CONCURRENCY);
        assert_eq!(settings.api_base_url, DEFAULT_API_BASE);
        assert_eq!(settings.scan.dpi, 600);
        // Settings from before the setup wizard: it is shown once.
        assert!(!settings.setup_done);
        assert_eq!(settings.default_sources, vec![SourceKind::Folder]);
        assert_eq!(settings.default_subcategory, "");
        assert!(settings.titles.is_empty());
    }

    /// A settings file that doesn't parse reads as no settings at all (`load`), so a title template with a part
    /// or a rule this version doesn't know must still parse: it only says less.
    #[test]
    fn title_templates_of_a_newer_version_still_load() {
        use crate::model::{TitleField, TitleKind, TitleOnly};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"concurrency": 2, "titles": [{"id": "a", "name": " Mine ", "kind": "sport", "only": "numbered",
                "fields": ["name", "hologram", "serial", "name"], "pinned": ["name"]}]}"#,
        )
        .unwrap();
        let store = SettingsStore::load(path.clone());
        assert_eq!(store.get().concurrency, 2);
        let read = store.get().titles;
        assert_eq!(
            (read[0].kind, read[0].only),
            (TitleKind::Sport, TitleOnly::Unknown)
        );
        store.update(store.get()).unwrap();
        let stored = &store.get().titles[0];
        assert_eq!(stored.name, "Mine");
        assert_eq!(stored.fields, vec![TitleField::Name, TitleField::Serial]);
        assert_eq!(stored.pattern, "{name} {serial}");

        // A pattern of a newer version's parts, and a kind this one knows since comics have titles.
        std::fs::write(
            &path,
            r#"{"titles": [{"name": "Comics", "kind": "comics", "only": "regular",
                "pattern": "{name} #{number} {hologram} Auto"}]}"#,
        )
        .unwrap();
        let read = SettingsStore::load(path).get().titles;
        assert_eq!(
            (read[0].kind, read[0].only),
            (TitleKind::Comics, TitleOnly::Regular)
        );
        assert_eq!(read[0].pattern, "{name} #{number} {hologram} Auto");
    }

    #[test]
    fn parallel_requests_are_capped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"concurrency": 8}"#).unwrap();
        let store = SettingsStore::load(path);
        assert_eq!(store.get().concurrency, MAX_CONCURRENCY);
        store
            .update(Settings {
                concurrency: 16,
                ..store.get()
            })
            .unwrap();
        assert_eq!(store.get().concurrency, MAX_CONCURRENCY);
    }

    #[test]
    fn base_url_is_normalized() {
        assert_eq!(
            normalize_base(" https://example.com/ "),
            "https://example.com"
        );
        assert_eq!(normalize_base(""), DEFAULT_API_BASE);
    }

    #[test]
    fn secrets_survive_saving_and_a_new_keyset_disconnects_ebay() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::for_test(dir.path().join("s.json"), Settings::default(), "tok");
        store.set_secret(Secret::EbayCert, " cert ").unwrap();
        store.set_secret(Secret::EbayRefresh, "refresh").unwrap();
        store
            .update_ebay(|e| e.username = Some("seller".into()))
            .unwrap();

        let mut edited = store.view().settings;
        assert!(
            edited.fallback_secrets.is_empty(),
            "the UI never sees secrets"
        );
        edited.ebay.location_key = "home".into();
        edited.ebay.username = None;
        store.update(edited.clone()).unwrap();
        assert_eq!(store.token().as_deref(), Some("tok"));
        assert_eq!(store.secret(Secret::EbayCert).as_deref(), Some("cert"));
        let view = store.view();
        assert!(view.ebay_cert_set && view.ebay_connected);
        assert_eq!(view.settings.ebay.username.as_deref(), Some("seller"));
        assert_eq!(view.settings.ebay.location_key, "home");

        edited.ebay.sandbox = true;
        store.update(edited).unwrap();
        let view = store.view();
        assert!(view.ebay_cert_set && !view.ebay_connected);
        assert_eq!(view.settings.ebay.username, None);
        assert_eq!(view.settings.ebay.location_key, "");

        let reloaded = SettingsStore::load(dir.path().join("s.json"));
        assert_eq!(reloaded.get().fallback_secrets.len(), 1);
    }

    #[test]
    fn llm_keys_and_models() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.json");
        let store = SettingsStore::for_test(path.clone(), Settings::default(), "tok");
        assert!(store.view().llm_keys.is_empty());
        store
            .set_secret(Secret::LlmKey(LlmService::Claude), " key-of-claude ")
            .unwrap();
        // The UI learns which services have a key, never the key.
        let view = store.view();
        assert_eq!(view.llm_keys, [LlmService::Claude]);
        let shown = serde_json::to_string(&view).unwrap();
        assert!(!shown.contains("key-of-claude"), "{shown}");
        assert_eq!(
            store.secret(Secret::LlmKey(LlmService::Claude)).as_deref(),
            Some("key-of-claude")
        );
        assert_eq!(store.secret(Secret::LlmKey(LlmService::OpenAi)), None);

        let mut edited = view.settings;
        edited.llm.service = LlmService::Claude;
        edited.llm.openai_model = " gpt-5.5 ".into();
        edited.llm.claude_model = " ".into();
        edited.llm.api_base = "https://elsewhere.example".into();
        store.update(edited).unwrap();
        let llm = store.get().llm;
        assert_eq!(llm.model(LlmService::OpenAi), "gpt-5.5");
        assert_eq!(
            llm.model(LlmService::Claude),
            LlmSettings::default().claude_model,
            "emptied = the one to start with"
        );
        assert_eq!(llm.api_base, "", "keys go to the services only");
        store
            .set_secret(Secret::LlmKey(LlmService::Claude), "")
            .unwrap();
        assert!(store.view().llm_keys.is_empty());

        // A service of a newer version doesn't lose the other settings.
        std::fs::write(&path, r#"{"concurrency": 2, "llm": {"service": "other"}}"#).unwrap();
        let read = SettingsStore::load(path).get();
        assert_eq!(
            (read.concurrency, read.llm.service),
            (2, LlmService::OpenAi)
        );
    }

    #[test]
    fn another_selling_site_needs_its_own_policies() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::for_test(dir.path().join("s.json"), Settings::default(), "tok");
        let mut edited = store.view().settings;
        edited.ebay.fulfillment_policy_id = "us-ship".into();
        edited.ebay.payment_policy_id = "us-pay".into();
        edited.ebay.return_policy_id = "us-return".into();
        edited.ebay.location_key = "home".into();
        store.update(edited.clone()).unwrap();

        edited.ebay.marketplace = "EBAY_DE".into();
        store.update(edited.clone()).unwrap();
        let ebay = store.get().ebay;
        assert_eq!(ebay.marketplace, "EBAY_DE");
        assert_eq!(
            (&*ebay.fulfillment_policy_id, &*ebay.return_policy_id),
            ("", "")
        );
        assert_eq!(ebay.location_key, "home", "a location serves every site");

        edited.ebay.marketplace = "EBAY_FR".into();
        edited.ebay.fulfillment_policy_id = "fr-ship".into();
        store.update(edited).unwrap();
        let ebay = store.get().ebay;
        assert_eq!(
            ebay.fulfillment_policy_id, "fr-ship",
            "chosen with the site"
        );
    }
}
