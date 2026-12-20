//! Types shared by the database, the runner and the UI (serialized camelCase for TypeScript).

use serde::{Deserialize, Serialize};
use serde_json::Value;

macro_rules! str_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? } default $default:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
        #[serde(rename_all = "snake_case")]
        pub enum $name {
            $(#[serde(rename = $text)] $variant,)+
        }

        #[allow(dead_code)]
        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text,)+ }
            }

            pub fn parse(text: &str) -> Self {
                match text { $($text => $name::$variant,)+ _ => $name::$default }
            }
        }

        impl Default for $name {
            fn default() -> Self { $name::$default }
        }
    };
}

str_enum!(
    /// Where a session's images come from.
    SourceKind { Folder = "folder", WatchFolder = "watch_folder", Scanner = "scanner", Csv = "csv" } default Folder
);

str_enum!(
    /// Which recognition endpoint a session uses; `Auto` asks `/process` first.
    IdMode { Auto = "auto", Tcg = "tcg", Sport = "sport", Comics = "comics", Slab = "slab" } default Auto
);

str_enum!(
    /// What identifies, grades or crops the cards: the Ximilar API, a vision language model on this computer, an AI
    /// agent connected over MCP that reads each card's pictures (`next_cards_to_identify` / `identify_cards`), or an
    /// LLM service asked over its API with the user's own key (`crate::llm`).
    Engine { Ximilar = "ximilar", Local = "local", Agent = "agent", Llm = "llm" } default Ximilar
);

str_enum!(
    /// The LLM service an `Engine::Llm` stage asks. OpenRouter passes a request on to the models of many makers.
    LlmService { OpenAi = "openai", Claude = "claude", OpenRouter = "openrouter" } default OpenAi
);

/// A service a newer version knows and this one doesn't reads as the first: an unknown word in the settings would
/// otherwise lose all of them.
pub fn known_llm_service<'de, D: serde::Deserializer<'de>>(d: D) -> Result<LlmService, D::Error> {
    Ok(LlmService::parse(&String::deserialize(d)?))
}

impl LlmService {
    pub const ALL: [LlmService; 3] = [
        LlmService::OpenAi,
        LlmService::Claude,
        LlmService::OpenRouter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LlmService::OpenAi => "OpenAI",
            LlmService::Claude => "Claude",
            LlmService::OpenRouter => "OpenRouter",
        }
    }
}

str_enum!(
    /// Where an identified card's price comes from: none, the price statistics Ximilar's identification returns
    /// (only when Ximilar identifies), the card's active eBay listings (Browse API, the user's keyset), or an AI
    /// agent over MCP (`next_cards_to_price` / `price_cards`). `Ebay` counts every listing the search finds;
    /// `EbayLocal` and `EbayAgent` have the local model, or the agent, keep only the listings that are the card
    /// first. Each of the three takes the median of what counts.
    Prices {
        Off = "off",
        Ximilar = "ximilar",
        Ebay = "ebay",
        Agent = "agent",
        EbayLocal = "ebay_local",
        EbayAgent = "ebay_agent",
    } default Off
);

str_enum!(
    /// What a session does with each card: identify it (and grade it, price it…), only grade it, only tell its
    /// condition, or only cut it out of the image into a folder of card pictures.
    Task { Identify = "identify", Grade = "grade", Condition = "condition", Crop = "crop" } default Identify
);

str_enum!(
    /// A step of a card's pass through a session (`SessionOptions::stages` lists them; a pass takes them in the
    /// order of `SessionOptions::pass`). A pass cut short goes on at the stage the card still owes
    /// (`items.stage`), so nothing already paid for is asked again.
    Stage { Identify = "identify", Price = "price", Grade = "grade", Crop = "crop" } default Identify
);

impl Stage {
    pub fn find(text: &str) -> Option<Self> {
        [Stage::Identify, Stage::Price, Stage::Grade, Stage::Crop]
            .into_iter()
            .find(|s| s.as_str() == text)
    }
}

str_enum!(
    /// The file type cropped pictures are saved as: JPEG (re-encoded), PNG (lossless, large) or WebP (Ximilar's own
    /// file as it comes; lossless when Cardloader cuts the card itself).
    CropFormat { Jpeg = "jpg", Png = "png", Webp = "webp" } default Jpeg
);

impl CropFormat {
    pub fn extension(self) -> &'static str {
        self.as_str()
    }
}

str_enum!(
    /// Which card-grader endpoint runs after recognition, if any.
    GradingMode { Off = "off", Condition = "condition", Grade = "grade", Centering = "centering" } default Off
);

str_enum!(
    /// How source images become items: one image per card, or front + back pairs.
    Pairing { Single = "single", FrontBack = "front_back" } default Single
);

str_enum!(
    SessionStatus {
        Draft = "draft",
        Running = "running",
        Paused = "paused",
        Stopped = "stopped",
        Completed = "completed",
        Failed = "failed",
    } default Draft
);

str_enum!(
    ItemStatus {
        Queued = "queued",
        Recognizing = "recognizing",
        Grading = "grading",
        Done = "done",
        Error = "error",
    } default Queued
);

str_enum!(
    /// Where a card's eBay listing is: an unpublished offer, published to go live later (`ebay_starts_at`), live,
    /// sold, or ended without a sale.
    EbayStatus {
        Draft = "draft",
        Scheduled = "scheduled",
        Listed = "listed",
        Sold = "sold",
        Ended = "ended",
    } default Draft
);

str_enum!(
    /// An ungraded card's condition, on the four-step scale eBay uses for trading and sports cards (each
    /// marketplace names the steps its own way).
    CardCondition {
        NearMint = "near_mint",
        Excellent = "excellent",
        VeryGood = "very_good",
        Poor = "poor",
    } default NearMint
);

impl CardCondition {
    /// A condition as graders and marketplaces write it ("Near Mint", "Lightly Played", "LP", …), if known.
    pub fn read(text: &str) -> Option<CardCondition> {
        let t = text.trim().to_ascii_lowercase();
        // "Lightly Played (Excellent)": eBay's trading card steps carry the sports name in brackets.
        let t = t.split(" (").next().unwrap_or_default();
        let t = t
            .trim_start_matches("raw - ")
            .trim_end_matches(" or better");
        Some(match t {
            "gem mint" | "mint" | "near mint" | "nm" | "nm-mt" | "near mint-mint" => {
                CardCondition::NearMint
            }
            "excellent" | "ex" | "lightly played" | "light played" | "lp" => {
                CardCondition::Excellent
            }
            "very good" | "vg" | "good" | "moderately played" | "mp" => CardCondition::VeryGood,
            "poor" | "fair" | "heavily played" | "hp" | "damaged" | "dmg" | "played" => {
                CardCondition::Poor
            }
            _ => return None,
        })
    }

    /// [`CardCondition::read`] on the scale the condition was graded on (a scale id or name, e.g. `cardmarket`):
    /// Cardmarket's "Light Played" is below its "Good", where Whatnot's is the step below Near Mint.
    pub fn read_on(text: &str, scale: Option<&str>) -> Option<CardCondition> {
        let cardmarket = scale.is_some_and(|s| s.eq_ignore_ascii_case("cardmarket"));
        if cardmarket && text.trim().eq_ignore_ascii_case("light played") {
            return Some(CardCondition::VeryGood);
        }
        CardCondition::read(text)
    }
}

str_enum!(
    ColorMode { Color = "color", Gray = "gray", Bw = "bw" } default Color
);

str_enum!(
    MultifeedMode { Off = "off", Default = "default" } default Off
);

str_enum!(
    /// How scanned pages are turned before use, for cards fed into the scanner the other way up.
    ScanRotation { None = "none", UpsideDown = "upside_down" } default None
);

/// Scanner settings; tuned for trading cards by default.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ScanSettings {
    pub dpi: u32,
    pub color: ColorMode,
    pub duplex: bool,
    pub page_width_mm: f32,
    pub page_height_mm: f32,
    pub multifeed: MultifeedMode,
    pub rotation: ScanRotation,
    /// Duplex: the scanner's first side of each card is the card's back (cards fed back side up).
    pub back_first: bool,
}

impl Default for ScanSettings {
    fn default() -> Self {
        ScanSettings {
            dpi: 600,
            color: ColorMode::Color,
            duplex: true,
            page_width_mm: 66.0,
            page_height_mm: 92.0,
            multifeed: MultifeedMode::Off,
            rotation: ScanRotation::None,
            back_first: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionOptions {
    /// Identify the cards, or only grade or crop them. Neither identifies, so nothing about identification or
    /// Cards Cloud below applies; a crop session doesn't grade either.
    pub task: Task,
    /// Also save each card cropped (a crop-only session always does).
    pub save_crops: bool,
    /// Where the cropped pictures go; empty = `crops` in the session's own folder.
    pub crop_folder: String,
    /// Let Ximilar even out the levels and sharpen the crop (its `level`, on by default). Only Ximilar's crops.
    pub crop_level: bool,
    /// The file type the crops are saved as.
    pub crop_format: CropFormat,
    /// Ask the id endpoints for price statistics.
    pub price_stats: bool,
    /// Read slab labels (slab_id) when the card is in a graded slab.
    pub slab: bool,
    pub grading: GradingMode,
    /// Condition scale for `GradingMode::Condition`: ebay, tcgplayer, ximilar or cardmarket.
    pub condition_mode: String,
    pub pairing: Pairing,
    /// Send each card's back to recognition with its front (sports cards and custom endpoints; needs
    /// front + back pairing).
    pub both_sides: bool,
    /// Let sport_id use Ximilar's generative model for cards it can't match (billed extra when used).
    pub magic_ai: bool,
    /// A recognition endpoint path to call instead of the standard one (empty: the standard endpoints).
    pub custom_endpoint: String,
    /// Send each image as one card covering the whole picture, so Ximilar skips its card detection (images
    /// already cropped to the card).
    pub skip_detection: bool,
    /// Assert what is known about every card, so recognition skips classifying it: its type (from the id
    /// mode), side (front, and back for the back image) and that it is upright.
    pub known_category: bool,
    pub known_side: bool,
    pub known_rotation: bool,
    /// Trading cards' writing system sent to tcg_id (`recognition::ALPHABETS`); empty = detected.
    pub alphabet: String,
    /// The game (TCG) or sport of every card (`recognition::TCG_GAMES`, `SPORTS`); empty = detected.
    pub subcategory: String,
    pub scan: ScanSettings,
    /// Mirror the session to Ximilar Cards Cloud while it runs.
    pub sync_remote: bool,
    /// What identifies the cards (and, for a session that doesn't identify, what grades them unless
    /// `grade_engine` says).
    pub engine: Engine,
    /// What grades the cards; `None` (sessions made before engines were chosen per task) = `engine`.
    pub grade_engine: Option<Engine>,
    /// Where prices come from; `None` (older sessions) = Ximilar's price statistics when `price_stats`.
    pub prices: Option<Prices>,
    /// What crops the cards: Ximilar cuts them itself, anyone else gives each card's corners and Cardloader cuts it (`crate::crop`). `None` (sessions made before crops had engines) = Ximilar,
    /// whatever `engine` is.
    pub crop_engine: Option<Engine>,
    /// The eBay site its cards are priced on (`sites::SITES`); empty = Settings' search site.
    pub ebay_site: String,
    /// The local model (`crate::local::catalog`) when identification, grading or cropping is `Local`.
    pub local_model: String,
    /// The LLM service when identification, grading or cropping is `Llm`: one for all of them, like the local model.
    #[serde(deserialize_with = "known_llm_service")]
    pub llm_service: LlmService,
    /// The service's model; empty = the one Settings has for the service (`LlmSettings::model`).
    pub llm_model: String,
    /// What identifies the cards writes their listing titles too (an AI agent, the local model or an LLM service).
    pub write_titles: bool,
    /// The title template (`TitleTemplate::id`) its cards are listed with; empty = the first that is for each card,
    /// `title::USUAL` = none of them (`title::for_session`).
    pub title_template: String,
    /// The user's instructions for the AI agent that identifies, prices, grades or crops this session's cards, given
    /// with them after Settings' own (`McpSettings::instructions`).
    pub agent_instructions: String,
    /// Where its cards are kept ("Box 3, Row B"), a row of `locations`: each card gets it as its own location
    /// when it comes in.
    pub location_id: Option<i64>,
    /// The collection its cards go into as they come in ("For sale"), a row of `collections`; none = none.
    pub collection_id: Option<i64>,
}

impl Default for SessionOptions {
    fn default() -> Self {
        SessionOptions {
            task: Task::Identify,
            save_crops: false,
            crop_folder: String::new(),
            crop_level: true,
            crop_format: CropFormat::Jpeg,
            price_stats: true,
            slab: false,
            grading: GradingMode::Off,
            condition_mode: "ebay_tcg".into(),
            pairing: Pairing::Single,
            both_sides: false,
            magic_ai: false,
            custom_endpoint: String::new(),
            skip_detection: false,
            known_category: false,
            known_side: false,
            known_rotation: false,
            alphabet: String::new(),
            subcategory: String::new(),
            scan: ScanSettings::default(),
            sync_remote: false,
            engine: Engine::Ximilar,
            grade_engine: None,
            prices: None,
            crop_engine: None,
            ebay_site: String::new(),
            local_model: crate::local::catalog::DEFAULT_MODEL.into(),
            llm_service: LlmService::default(),
            llm_model: String::new(),
            write_titles: false,
            title_template: String::new(),
            agent_instructions: String::new(),
            location_id: None,
            collection_id: None,
        }
    }
}

impl SessionOptions {
    /// Only crops: nothing identified or graded.
    pub fn crops_only(&self) -> bool {
        self.task == Task::Crop
    }

    /// Saves cropped pictures of the cards, alone or with what else it does.
    pub fn crops(&self) -> bool {
        self.crops_only() || self.save_crops
    }

    pub fn identifies(&self) -> bool {
        self.task == Task::Identify
    }

    /// The card-grader endpoint the cards go to: a grade-only session grades (a full grade unless it asks for
    /// centering only), a condition-only session reads the condition, a crop session never grades.
    pub fn grading_mode(&self) -> GradingMode {
        match (self.task, self.grading) {
            (Task::Identify, mode) => mode,
            (Task::Grade, GradingMode::Centering) => GradingMode::Centering,
            (Task::Grade, _) => GradingMode::Grade,
            (Task::Condition, _) => GradingMode::Condition,
            (Task::Crop, _) => GradingMode::Off,
        }
    }

    /// What happens to each card, in order: its identification, its price (unless Ximilar's identification brought
    /// it), its grading (a job of the card-grader, the local model or an AI agent), its crop (a job of the
    /// card-grader, or cut here at the corners the local model or an AI agent gives).
    pub fn stages(&self) -> Vec<Stage> {
        [
            (self.identifies(), Stage::Identify),
            // Ximilar's prices come with its identification: no stage of their own.
            (
                !matches!(self.prices(), Prices::Off | Prices::Ximilar),
                Stage::Price,
            ),
            (self.grading_mode() != GradingMode::Off, Stage::Grade),
            (self.crops(), Stage::Crop),
        ]
        .into_iter()
        .filter_map(|(on, stage)| on.then_some(stage))
        .collect()
    }

    /// What grades the cards. An AI agent only where the session says so: one that an agent identifies and that
    /// names no grade engine is from before agents graded, and goes on grading with Ximilar.
    pub fn grade_engine(&self) -> Engine {
        self.grade_engine.unwrap_or(match self.engine {
            Engine::Agent => Engine::Ximilar,
            engine => engine,
        })
    }

    /// How long a stage may hold a card up, which is what orders a pass: 0 identifying it (a price needs to know
    /// the card; nothing else does, but it is what the user waits for), 1 a call answered at once (Ximilar, an
    /// eBay search), 2 an LLM service (seconds, several cards at a time), 3 the model on this computer (one card at
    /// a time, tens of seconds each), 4 an AI agent (whenever it comes, if it does).
    fn wait(&self, stage: Stage) -> u8 {
        let (quick, llm, local, agent) = (1, 2, 3, 4);
        match stage {
            Stage::Identify => 0,
            Stage::Price => match self.prices() {
                Prices::Agent | Prices::EbayAgent => agent,
                Prices::EbayLocal => local,
                _ => quick,
            },
            Stage::Grade if self.grades_by_agent() => agent,
            Stage::Grade if self.grades_locally() => local,
            Stage::Grade if self.grades_by_llm() => llm,
            Stage::Grade => quick,
            Stage::Crop if self.crops_by_agent() => agent,
            Stage::Crop if self.crops_locally() => local,
            Stage::Crop if self.crops_by_llm() => llm,
            Stage::Crop => quick,
        }
    }

    /// `stages` in the order a card's pass takes them: identification first, then what answers at once before
    /// what the local model does, and what waits for an AI agent last. A grade asked of Ximilar is then never
    /// held up behind a price an agent hasn't given yet, and grading and crops don't need the card identified.
    pub fn in_pass_order(&self, mut stages: Vec<Stage>) -> Vec<Stage> {
        stages.sort_by_key(|s| (self.wait(*s), *s as u8));
        stages
    }

    /// The session's stages in the order a card's pass takes them (`in_pass_order`).
    pub fn pass(&self) -> Vec<Stage> {
        self.in_pass_order(self.stages())
    }

    /// Where a card owing `owed` goes on in a pass of `stages` (in pass order): at that stage, or, when the
    /// options dropped it since, at the first one left that would have followed it (none: the pass is over).
    pub fn resume(&self, stages: &[Stage], owed: Stage) -> usize {
        if let Some(at) = stages.iter().position(|s| *s == owed) {
            return at;
        }
        let mut with = stages.to_vec();
        with.push(owed);
        let with = self.in_pass_order(with);
        let after: Vec<Stage> = with
            .iter()
            .skip_while(|s| **s != owed)
            .skip(1)
            .copied()
            .collect();
        stages
            .iter()
            .position(|s| after.contains(s))
            .unwrap_or(stages.len())
    }

    /// Where the cards' prices come from. Only identified cards are priced, and Ximilar's price statistics come
    /// only with its identification.
    pub fn prices(&self) -> Prices {
        let prices = self.prices.unwrap_or(if self.price_stats {
            Prices::Ximilar
        } else {
            Prices::Off
        });
        match prices {
            _ if !self.identifies() => Prices::Off,
            Prices::Ximilar if self.engine != Engine::Ximilar => Prices::Off,
            prices => prices,
        }
    }

    /// Identified on this computer.
    pub fn identifies_locally(&self) -> bool {
        self.identifies() && self.engine == Engine::Local
    }

    /// One of the user's title templates was chosen for the session: it is followed exactly.
    pub fn title_chosen(&self) -> bool {
        !self.title_template.is_empty() && self.title_template != crate::ebay::title::USUAL
    }

    /// Whoever identifies the cards writes their listing titles too. Ximilar writes none, and an AI agent or an LLM
    /// service none where a chosen template makes them: their fields are all it needs. The local model is asked all the
    /// same, for the details the template's parts name (`local::title`).
    pub fn writes_titles(&self) -> bool {
        self.write_titles
            && self.identifies()
            && match self.engine {
                Engine::Ximilar => false,
                Engine::Agent | Engine::Llm => !self.title_chosen(),
                Engine::Local => true,
            }
    }

    /// Graded by Ximilar: an async job of the card-grader.
    pub fn grades_by_ximilar(&self) -> bool {
        self.grading_mode() != GradingMode::Off && self.grade_engine() == Engine::Ximilar
    }

    /// Graded on this computer.
    pub fn grades_locally(&self) -> bool {
        self.grading_mode() != GradingMode::Off && self.grade_engine() == Engine::Local
    }

    /// Identified by an LLM service.
    pub fn identifies_by_llm(&self) -> bool {
        self.identifies() && self.engine == Engine::Llm
    }

    /// Graded by an LLM service: it rates each side, Cardloader works out the card's grade.
    pub fn grades_by_llm(&self) -> bool {
        self.grading_mode() != GradingMode::Off && self.grade_engine() == Engine::Llm
    }

    /// Cut here at the corners an LLM service finds.
    pub fn crops_by_llm(&self) -> bool {
        self.crops() && self.crop_engine() == Engine::Llm
    }

    /// Asks an LLM service for something: the user's key for it is needed.
    pub fn uses_llm(&self) -> bool {
        self.identifies_by_llm() || self.grades_by_llm() || self.crops_by_llm()
    }

    /// Graded by an AI agent over MCP: it rates each side, Cardloader works out the card's grade.
    pub fn grades_by_agent(&self) -> bool {
        self.grading_mode() != GradingMode::Off && self.grade_engine() == Engine::Agent
    }

    /// What crops the cards (unless it says otherwise, Ximilar: also in a local or an agent's session).
    pub fn crop_engine(&self) -> Engine {
        self.crop_engine.unwrap_or(Engine::Ximilar)
    }

    /// Cropped by Ximilar: an async job of the card-grader.
    pub fn crops_by_ximilar(&self) -> bool {
        self.crops() && self.crop_engine() == Engine::Ximilar
    }

    /// Cut here at the corners the local model finds.
    pub fn crops_locally(&self) -> bool {
        self.crops() && self.crop_engine() == Engine::Local
    }

    /// Cut here at the corners an AI agent gives over MCP.
    pub fn crops_by_agent(&self) -> bool {
        self.crops() && self.crop_engine() == Engine::Agent
    }

    /// Priced from the eBay listings the model on this computer keeps.
    pub fn prices_locally(&self) -> bool {
        self.prices() == Prices::EbayLocal
    }

    /// Identified, graded, cropped or priced by the model on this computer.
    pub fn uses_local(&self) -> bool {
        self.identifies_locally()
            || self.grades_locally()
            || self.crops_locally()
            || self.prices_locally()
    }

    /// Identified by an AI agent over MCP. It can also price, grade and crop, each where the session says so.
    pub fn agent(&self) -> bool {
        self.engine == Engine::Agent && self.identifies()
    }

    /// Priced by an AI agent over MCP: on its own, or from the eBay listings Cardloader found for it.
    pub fn prices_by_agent(&self) -> bool {
        matches!(self.prices(), Prices::Agent | Prices::EbayAgent)
    }

    /// The agent that prices the cards gets each card's eBay listings and says which are the card; the price is
    /// Cardloader's (their median), not the agent's.
    pub fn agent_picks_listings(&self) -> bool {
        self.prices() == Prices::EbayAgent
    }

    /// Prices the cards from their active eBay listings, whoever says which of them count.
    pub fn uses_ebay(&self) -> bool {
        matches!(
            self.prices(),
            Prices::Ebay | Prices::EbayLocal | Prices::EbayAgent
        )
    }

    /// Calls the Ximilar API for something: identifying, grading, cropping or syncing. A session whose stages all
    /// run elsewhere runs without a token.
    pub fn uses_api(&self) -> bool {
        self.crops_by_ximilar()
            || (self.identifies() && (self.sync_remote || self.engine == Engine::Ximilar))
            || self.grades_by_ximilar()
    }
}

/// An amount in one currency (ISO 4217): totals of prices in different currencies are kept apart.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Money {
    pub currency: String,
    pub total: f64,
}

/// Prices, grading or crops added to a session's identified cards after its run (`AppState::add_to_cards`): what
/// to add, and by what.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AddToCards {
    /// From eBay's listings or by an AI agent (Ximilar's come only with its identification).
    pub prices: Option<Prices>,
    /// A full grade, centering, or the condition.
    pub grading: Option<GradingMode>,
    /// What grades; default: the session's.
    pub grade_engine: Option<Engine>,
    /// The condition scale (`tcgplayer`, `cardmarket`, `ebay_tcg`, …); default: the session's.
    pub condition_mode: Option<String>,
    /// The local model that grades or crops; default: the session's.
    pub local_model: Option<String>,
    /// The LLM service that grades or crops, and its model (empty = Settings' for the service); default: the
    /// session's.
    pub llm_service: Option<LlmService>,
    pub llm_model: Option<String>,
    /// Save each card cropped.
    pub crops: bool,
    /// What crops; default: the session's.
    pub crop_engine: Option<Engine>,
    /// Where the crops go; default: the session's (empty = `crops` in its own folder).
    pub crop_folder: Option<String>,
    /// Default: the session's.
    pub crop_format: Option<CropFormat>,
    /// Ximilar's levels and sharpening; default: the session's.
    pub crop_level: Option<bool>,
    /// The eBay site prices come from (`EBAY_DE`, …); default: the session's.
    pub ebay_site: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCounts {
    pub total: i64,
    pub done: i64,
    pub errors: i64,
    pub queued: i64,
    pub in_progress: i64,
    pub grading: i64,
    pub synced: i64,
    /// The cards' prices in US dollars (`values` has every currency).
    pub total_price: f64,
    /// The cards' prices by currency, the largest first.
    pub values: Vec<Money>,
    pub ebay_drafts: i64,
    /// Published to go live later.
    #[serde(default)]
    pub ebay_scheduled: i64,
    pub ebay_listed: i64,
    pub ebay_sold: i64,
    /// Identified cards nobody has accepted or corrected yet.
    pub to_review: i64,
    /// Paid Ximilar API calls the cards took.
    pub calls: i64,
    /// Tokens LLM services read (instructions and pictures) and wrote (answers, thinking included) for the cards.
    #[serde(default)]
    pub input_tokens: i64,
    #[serde(default)]
    pub output_tokens: i64,
    /// Identified cards in their price stage (searching eBay, or waiting for an AI agent's price).
    pub pricing: i64,
    /// Cards in their crop stage: being cut here, or waiting for an AI agent's corners.
    pub cropping: i64,
    /// Cards in their grade stage: being graded here, or waiting for an AI agent's grades (`grading` counts the
    /// cards of that status, which also wait for a price, a crop or a job at Ximilar).
    pub grade_stage: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub name: String,
    pub source_kind: SourceKind,
    pub source_ref: String,
    pub id_mode: IdMode,
    pub options: SessionOptions,
    pub status: SessionStatus,
    pub error: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub remote_session_id: Option<String>,
    pub sync_error: Option<String>,
    pub ebay_error: Option<String>,
    pub ebay_checked_at: Option<String>,
    pub counts: SessionCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSession {
    pub name: String,
    pub source_kind: SourceKind,
    pub source_ref: String,
    pub id_mode: IdMode,
    pub options: SessionOptions,
}

/// The card fields of a match, named as Cards Cloud names them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardFields {
    pub name: String,
    pub full_name: String,
    pub set_name: String,
    pub set_code: String,
    pub card_number: String,
    pub series: String,
    pub year: String,
    pub subcategory: String,
    /// Who made the card ("Topps"). This and the three below are details of the card, not what tells it from
    /// another: Cards Cloud doesn't take them, and typing one leaves the review as it was.
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub team: String,
    /// The copy's serial number as printed ("43/75").
    #[serde(default)]
    pub serial: String,
    /// What a seller says about the card in a title ("RC Auto"): only ever typed, by the user, a CSV or an agent.
    #[serde(default)]
    pub features: String,
}

impl CardFields {
    pub fn trim(&mut self) {
        for field in [
            &mut self.name,
            &mut self.full_name,
            &mut self.set_name,
            &mut self.set_code,
            &mut self.card_number,
            &mut self.series,
            &mut self.year,
            &mut self.subcategory,
            &mut self.brand,
            &mut self.team,
            &mut self.serial,
            &mut self.features,
        ] {
            *field = field.trim().to_string();
        }
    }

    /// "Name Set #number" from the fields there are.
    pub fn composed_full_name(&self) -> String {
        let number = (!self.card_number.is_empty()).then(|| format!("#{}", self.card_number));
        [Some(self.name.clone()), Some(self.set_name.clone()), number]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// One part of a listing title (`ebay::title`). A name this version doesn't know (a file from a newer one) reads
/// as `Unknown` and is left out: a settings file that doesn't parse would lose every setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TitleField {
    Year,
    /// The game, or the sport.
    Game,
    Brand,
    Set,
    SetCode,
    Name,
    /// The variant, parallel or insert (`CardFields::series`).
    Series,
    Features,
    /// The copy's serial number: `43/75`.
    Serial,
    /// The serial's print run: `/75`.
    PrintRun,
    /// The card number as printed (`125`); a template of parts writes it `#125`.
    Number,
    Team,
    /// A slab's grader and grade: `PSA 9.5`.
    Grade,
    #[serde(other)]
    Unknown,
}

impl TitleField {
    /// Every part, in the order the editor offers them.
    pub const ALL: [TitleField; 13] = [
        TitleField::Year,
        TitleField::Game,
        TitleField::Brand,
        TitleField::Set,
        TitleField::SetCode,
        TitleField::Name,
        TitleField::Series,
        TitleField::Features,
        TitleField::Serial,
        TitleField::PrintRun,
        TitleField::Number,
        TitleField::Team,
        TitleField::Grade,
    ];

    /// The part's name in a pattern: `{printRun}`.
    pub fn key(self) -> &'static str {
        match self {
            TitleField::Year => "year",
            TitleField::Game => "game",
            TitleField::Brand => "brand",
            TitleField::Set => "set",
            TitleField::SetCode => "setCode",
            TitleField::Name => "name",
            TitleField::Series => "series",
            TitleField::Features => "features",
            TitleField::Serial => "serial",
            TitleField::PrintRun => "printRun",
            TitleField::Number => "number",
            TitleField::Team => "team",
            TitleField::Grade => "grade",
            TitleField::Unknown => "",
        }
    }

    /// The part a pattern's `{key}` names, case aside; `None` for a name no part has.
    pub fn of_key(key: &str) -> Option<TitleField> {
        Self::ALL
            .into_iter()
            .find(|f| f.key().eq_ignore_ascii_case(key))
    }
}

/// The kind of card a title template is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TitleKind {
    #[default]
    Any,
    Tcg,
    Sport,
    Comics,
    #[serde(other)]
    Unknown,
}

/// Which of those cards a title template is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TitleOnly {
    #[default]
    Any,
    /// Cards in a slab whose label was read.
    Graded,
    /// Cards whose features say so ("Auto", "Autograph").
    Autograph,
    /// Numbered cards, and sports cards whose series names a parallel.
    Parallel,
    /// Cards that are none of graded, autographed or a parallel.
    Regular,
    #[serde(other)]
    Unknown,
}

/// The parts of a listing title, in the user's order, for the cards it is for. The first template in the settings
/// that fits a card makes its title.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TitleTemplate {
    pub id: String,
    pub name: String,
    pub kind: TitleKind,
    pub only: TitleOnly,
    /// The parts in order, as `pattern` names them; written for older versions, which read only these.
    pub fields: Vec<TitleField>,
    /// The title with `{part}`s and the user's own words: `{name} {year} {set} Auto {printRun} #{number}`. Empty =
    /// `fields` with spaces between them (a template of an older version).
    pub pattern: String,
}

/// What a change to many cards at once writes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EditField {
    /// The card's own listing title.
    Title,
    Features,
    Brand,
    Team,
    Series,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EditPlace {
    Start,
    End,
    /// Instead of what is there; with no text, the field is emptied (a title: automatic again).
    Replace,
}

/// One change for many cards: a text added to (or put in place of) one of their fields or their titles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkEdit {
    pub field: EditField,
    pub place: EditPlace,
    pub text: String,
}

/// Whose titles to show (`AppState::preview_titles`): the cards named, else the newest identified ones, else
/// made-up ones.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TitleQuery {
    pub item_ids: Option<Vec<i64>>,
    /// A change not made yet: the titles are the ones it would give.
    pub edit: Option<BulkEdit>,
    /// Templates not saved yet, instead of the stored ones.
    pub templates: Option<Vec<TitleTemplate>>,
}

/// A card's listing title, now and after a change.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TitlePreview {
    /// None: a made-up card, shown while there are no cards yet.
    pub item_id: Option<i64>,
    pub seq: i64,
    pub thumb_path: Option<String>,
    /// The title as it is.
    pub before: String,
    /// The title after the change asked about; without one, the same.
    pub title: String,
    /// `title` is the card's own, not a template's.
    pub custom: bool,
    /// What the template makes for the card, whether or not it has its own title.
    pub automatic: String,
    /// The template that makes it; empty = the built-in one.
    pub template: String,
    /// Parts the card has that didn't fit.
    pub left_out: Vec<TitleField>,
    /// The change asked about changes this card.
    pub changed: bool,
    /// Why the card has no listing title, or can't take the change.
    pub problem: Option<String>,
}

/// What a change to many cards did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditedItems {
    pub changed: usize,
    /// Cards that couldn't take it (their title would be too long, they aren't identified).
    pub skipped: usize,
}

/// What a graded slab's label says, when the card is in one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlabLabel {
    pub company: String,
    pub grade: String,
    pub certificate: String,
}

/// One row of the session table.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemSummary {
    pub id: i64,
    pub session_id: String,
    pub seq: i64,
    pub status: ItemStatus,
    pub front_path: String,
    pub back_path: Option<String>,
    pub thumb_path: Option<String>,
    pub id_type: Option<String>,
    #[serde(flatten)]
    pub card: CardFields,
    pub confidence: Option<String>,
    pub distance: Option<f64>,
    pub price: Option<f64>,
    /// The price's currency (ISO 4217): USD unless it came from another eBay site, or an agent or CSV said so.
    #[serde(default = "usd")]
    pub price_currency: String,
    pub grade: Option<f64>,
    pub condition: Option<String>,
    pub slab: Option<SlabLabel>,
    pub error: Option<String>,
    pub synced: bool,
    pub updated_at: String,
    /// The user picked the match from the candidates.
    pub picked: bool,
    /// The user typed the card's fields or price.
    pub edited: bool,
    /// The user accepted the match (or corrected it).
    pub reviewed: bool,
    /// An AI agent (over MCP) accepted, picked or corrected it, not the user.
    pub agent_reviewed: bool,
    /// What the agent said about the card when it did.
    pub review_note: String,
    pub notes: String,
    /// Where the card is kept (a box, a binder page): the name of its location, read with the card.
    pub location: String,
    /// The name of the collection the card is in ("For sale", "Personal"); empty = none. A card is in one at most.
    #[serde(default)]
    pub collection: String,
    /// The card's location and collection themselves, rows of `locations` and `collections`.
    #[serde(default)]
    pub location_id: Option<i64>,
    #[serde(default)]
    pub collection_id: Option<i64>,
    /// The card's sale, once it sold (on eBay, or wherever the user says): it is out of stock.
    #[serde(default)]
    pub sold: Option<Sale>,
    /// The listing title someone wrote for this card; empty = the one its template makes (`ebay::title`).
    #[serde(default)]
    pub title: String,
    /// The stage of its pass the card is in or still owes after its first (`items.stage`): what an identified card
    /// in `grading` waits for. None while its first stage runs and once its pass ended.
    #[serde(default)]
    pub stage: Option<Stage>,
    /// The card's eBay listing, once one was attempted.
    pub ebay: Option<EbayListing>,
    /// What the user set for its eBay listing apart from the card itself.
    #[serde(default)]
    pub listing_plan: ListingPlan,
    /// Its listing as eBay was last sent it (`ebay::listing::fingerprint`). The UI is told only whether it has
    /// changed since, with the listing's preview.
    #[serde(skip)]
    pub ebay_sent: Option<String>,
    /// What its active eBay listings ask, once they were searched.
    pub market_range: Option<PriceRange>,
}

/// What the user set for a card's eBay listing apart from the card itself (`items.ebay_plan`, JSON). Every part
/// is plain and may be missing, so a plan a newer version wrote still reads.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ListingPlan {
    /// The price asked, in `currency`: the one of the site the card is listed on, or would be. `None`: its
    /// offer's price, else the card's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub currency: String,
    /// The condition an ungraded card is listed in (a `CardCondition`); empty: not chosen, which lists it as
    /// the first of them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// A few words of the seller's on an ungraded card's condition (eBay's condition description).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub condition_note: String,
    /// Buyers may make an offer (eBay's Best Offer).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub best_offer: bool,
    /// An offer of this share of the price or more is accepted at once, and one under `decline_percent` is
    /// declined at once; without them the seller answers each. Shares, not amounts: they follow the price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decline_percent: Option<f64>,
    /// The shipping (fulfillment) policy this listing is sold under, one of `shipping_site`'s; empty: the one
    /// in Settings.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub shipping_policy: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub shipping_site: String,
    /// The language the card is printed in: an ISO code of `ebay::lists::LANGUAGES` ("ja"), sent in the site's
    /// word for it. Empty: not said.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub language: String,
    /// Where the card was made: an ISO code of `ebay::lists::COUNTRIES` ("JP"). Empty: not said.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub country: String,
    /// Whether the card is signed. `None`: as its features say (yes for an autograph, nothing otherwise).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autographed: Option<bool>,
    /// eBay's "Vintage". `None`: not said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vintage: Option<bool>,
    /// The seller's own label for the listing (eBay's SKU, its "custom label"), as `listing::own_sku` takes
    /// one. Empty: Cardloader's (`listing::sku`). It is the listing's from when it is prepared, and can't be
    /// another while the card has an offer.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sku: String,
    /// This listing's own description (`listing::described`: plain text with `{parts}`). Empty: the wording
    /// in Settings, else Cardloader's description.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
}

impl ListingPlan {
    /// The price asked, when it is one in `currency`.
    pub fn price_in(&self, currency: &str) -> Option<f64> {
        self.price.filter(|_| self.currency == currency)
    }

    /// The condition chosen for the card, if one was.
    pub fn condition(&self) -> Option<CardCondition> {
        (!self.condition.is_empty()).then(|| CardCondition::parse(&self.condition))
    }

    /// The listing's own shipping policy on `site`, if it has one there.
    pub fn shipping_on(&self, site: &str) -> Option<&str> {
        (!self.shipping_policy.is_empty() && self.shipping_site == site)
            .then_some(self.shipping_policy.as_str())
    }

    /// What Best Offer accepts and declines at once for a listing at `price`: amounts under the price, the
    /// declined one under the accepted one. `None`: buyers can't make offers.
    pub fn offers_at(&self, price: f64) -> Option<(Option<f64>, Option<f64>)> {
        if !self.best_offer {
            return None;
        }
        let share = |percent: Option<f64>| {
            percent
                .filter(|p| p.is_finite() && *p > 0.0 && *p < 100.0)
                .map(|p| (price * p).round() / 100.0)
                .filter(|amount| *amount > 0.0 && *amount < price)
        };
        let accept = share(self.accept_percent);
        let decline = share(self.decline_percent).filter(|d| accept.is_none_or(|a| *d < a));
        Some((accept, decline))
    }
}

impl ItemSummary {
    /// The card's price when it is in US dollars: what TCGplayer, Whatnot, Shopify, eBay US and Cards Cloud are
    /// given. A price in another currency (another eBay site's) is left for the user to set there.
    pub fn usd_price(&self) -> Option<f64> {
        self.price_in(USD)
    }

    /// The card's price when it is in `currency`.
    pub fn price_in(&self, currency: &str) -> Option<f64> {
        self.price.filter(|_| self.price_currency == currency)
    }
}

/// What active eBay listings of a card ask, over those that are the card (see [`EbayMarket`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceRange {
    pub min: f64,
    pub max: f64,
    pub average: f64,
    pub median: f64,
    pub count: i64,
    pub currency: String,
}

impl PriceRange {
    /// The range of the listings that count, in the currency most of them ask in; none without a price.
    pub fn of(listings: &[MarketListing]) -> Option<PriceRange> {
        let counted: Vec<&MarketListing> = listings.iter().filter(|l| l.counted).collect();
        let mut currencies: Vec<&str> = counted.iter().map(|l| l.currency.as_str()).collect();
        currencies.sort_unstable();
        let currency = currencies
            .chunk_by(|a, b| a == b)
            .max_by_key(|run| run.len())?
            .first()?
            .to_string();
        let mut prices: Vec<f64> = counted
            .iter()
            .filter(|l| l.currency == currency && l.price.is_finite())
            .map(|l| l.price)
            .collect();
        prices.sort_by(|a, b| a.total_cmp(b));
        let n = prices.len();
        if n == 0 {
            return None;
        }
        let median = if n % 2 == 1 {
            prices[n / 2]
        } else {
            (prices[n / 2 - 1] + prices[n / 2]) / 2.0
        };
        let cents = |v: f64| (v * 100.0).round() / 100.0;
        Some(PriceRange {
            min: prices[0],
            max: prices[n - 1],
            average: cents(prices.iter().sum::<f64>() / n as f64),
            median: cents(median),
            count: n as i64,
            currency,
        })
    }
}

/// One active eBay listing found for a card. Who sells it isn't kept: nothing here reads it, and the owner of
/// the keyset answers to eBay for every user's name their application stores (its account deletion notices).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketListing {
    /// eBay's item id (`v1|…|0`).
    pub id: String,
    pub title: String,
    /// The asking price, or an auction's current bid.
    pub price: f64,
    pub currency: String,
    pub url: String,
    pub image: Option<String>,
    pub condition: String,
    /// FIXED_PRICE, AUCTION, BEST_OFFER.
    pub buying: Vec<String>,
    pub country: String,
    /// It is this card: its price counts in the range (all do until an agent or the user keeps only some).
    pub counted: bool,
}

/// A card's active listings on eBay, as last searched, and the range of those that are the card.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EbayMarket {
    pub query: String,
    /// The eBay site searched (`EBAY_DE`, …).
    #[serde(default = "us_site")]
    pub marketplace: String,
    pub category_id: Option<String>,
    pub searched_at: String,
    /// How many listings eBay has for the query: more than are kept here.
    pub total: i64,
    pub listings: Vec<MarketListing>,
    /// Why only some listings count (an agent's note), if it chose.
    pub note: String,
    pub range: Option<PriceRange>,
}

/// Who accepts, picks or corrects a card: the user in the app, or an AI agent over MCP saying why.
#[derive(Debug, Clone, PartialEq)]
pub enum Reviewer {
    User,
    Agent { note: String },
}

impl Reviewer {
    pub fn is_agent(&self) -> bool {
        matches!(self, Reviewer::Agent { .. })
    }

    /// The agent's note; none for the user.
    pub fn note(&self) -> Option<&str> {
        match self {
            Reviewer::User => None,
            Reviewer::Agent { note } => Some(note.trim()).filter(|n| !n.is_empty()),
        }
    }
}

/// A card's sale: it is no longer in stock.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sale {
    /// When it sold (RFC 3339).
    pub at: String,
    pub price: Option<f64>,
    /// The price's currency (ISO 4217).
    pub currency: String,
    /// Where it sold, as the user (or the eBay job) said: "eBay", "Whatnot", "Card show".
    pub via: String,
    /// It was pulled from where it is kept. Until then it is on the pick list.
    pub picked: bool,
}

/// What someone says of a sale when marking cards sold.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SaleInput {
    /// What each card sold for; none = each card's own price, in its currency.
    pub price: Option<f64>,
    /// The currency of `price`; empty = US dollars.
    pub currency: String,
    pub via: String,
    /// When they sold (RFC 3339, or a date); none = now.
    pub at: Option<String>,
    /// The cards still have to be pulled from where they are kept: they go on the pick list. A card handed over
    /// at a show doesn't.
    pub to_pick: bool,
}

/// What marking cards sold did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoldItems {
    /// Cards that are sold now (those sold before are left as they were).
    pub sold: usize,
    /// Of those, cards whose eBay draft or listing is being taken off eBay.
    pub ending: usize,
    /// Of those, cards that stay on eBay, since their listing couldn't be ended from here.
    pub still_listed: usize,
}

/// Which cards the Cards page (or an agent) asks for. Every part is plain text or a number, so a saved view
/// written by a newer version still reads (`Settings::card_views`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CardQuery {
    /// Text in the name, set, number, location, collection or notes.
    pub text: String,
    /// `review`, `graded`, `duplicates`, `agent`; anything else = all.
    pub filter: String,
    /// `in_stock` (not sold), `listed` (live on eBay), `unlisted` (in stock, not live on eBay), `sold`,
    /// `to_pick` (sold, not pulled yet); anything else = all (`stock`).
    pub stock: String,
    /// Only cards of this collection, by its id; `Some(NO_GROUP)` = of none.
    pub collection_id: Option<i64>,
    /// Only cards kept at this location; `Some(NO_GROUP)` = without one.
    pub location_id: Option<i64>,
    /// Where the card is on eBay: `on_ebay` (prepared, scheduled or live), `prepared` (an unpublished
    /// listing), `scheduled`, `live`, `ended`, `off_ebay` (none of the first three), `refused` (eBay's last
    /// answer for it was an error); anything else = any (`db::on_ebay`).
    pub ebay: String,
}

/// In a `CardQuery`: the cards in no collection, or kept nowhere. No row has this id.
pub const NO_GROUP: i64 = 0;

/// What cards are grouped by: a collection (what they are for), or a location (the box they are kept in). Each
/// is a row of its own table that cards, sessions and saved views refer to by id, so a new name or colour
/// changes that one row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupKind {
    Collection,
    Location,
}

impl GroupKind {
    /// Its table.
    pub fn table(self) -> &'static str {
        match self {
            GroupKind::Collection => "collections",
            GroupKind::Location => "locations",
        }
    }

    /// The column of `items` that refers to it.
    pub fn column(self) -> &'static str {
        match self {
            GroupKind::Collection => "collection_id",
            GroupKind::Location => "location_id",
        }
    }

    /// Where a session's options name it for the session's cards (`SessionOptions`), as a JSON path.
    pub fn option(self) -> &'static str {
        match self {
            GroupKind::Collection => "$.collectionId",
            GroupKind::Location => "$.locationId",
        }
    }

    /// For an error's text.
    pub fn what(self) -> &'static str {
        match self {
            GroupKind::Collection => "collection",
            GroupKind::Location => "location",
        }
    }
}

/// A search of the Cards page the user named, to come back to.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedView {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub query: CardQuery,
    /// Which of the page's tables shows the cards: `listings` (each card as its eBay listing), anything else =
    /// the cards' own. Plain text, as a query's parts are.
    pub layout: String,
}

/// A collection or a location with how many identified cards in stock it has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardGroup {
    pub id: i64,
    pub name: String,
    pub cards: i64,
    /// The badge's colour (`COLLECTION_COLORS`, for a collection and a location alike); empty = the plain one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// What its cards in stock are worth, by currency.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<Money>,
}

/// The colours a collection's or a location's badge can have, as the UI names them (`COLLECTION_COLORS` in `Inventory.tsx`).
pub const COLLECTION_COLORS: &[&str] = &[
    "gray", "red", "orange", "amber", "green", "teal", "blue", "violet", "pink",
];

/// What the cards are grouped by: the collections and locations in use, and how many sold cards wait to be pulled.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    /// By name.
    pub collections: Vec<CardGroup>,
    /// In the order one walks them: "Box 2" before "Box 10".
    pub locations: Vec<CardGroup>,
    pub to_pick: i64,
}

/// A card on the Cards page: an identified card of any session, with how many such cards there are.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardRow {
    #[serde(flatten)]
    pub item: ItemSummary,
    pub session_name: String,
    /// Identified cards with the same name, set and number, this one included.
    pub copies: i64,
}

/// The cards matching a search: the first `limit` and the totals of all of them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardSearch {
    pub cards: Vec<CardRow>,
    pub total: i64,
    /// The matches' prices in US dollars (`values` has every currency).
    pub value: f64,
    /// The matches' prices by currency, the largest first.
    pub values: Vec<Money>,
}

/// What the user can change on a card by hand.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemEdit {
    #[serde(flatten)]
    pub card: CardFields,
    pub price: Option<f64>,
    pub notes: String,
    pub location: String,
    /// The card's own listing title; empty = automatic.
    #[serde(default)]
    pub title: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EbayListing {
    /// None: nothing is on eBay yet (the first attempt failed).
    pub status: Option<EbayStatus>,
    pub price: Option<f64>,
    /// The site the offer is on (`sites::SITES`), and `price`'s currency.
    pub marketplace: String,
    pub currency: String,
    pub listing_id: Option<String>,
    /// The start its offer carries (RFC 3339, UTC): when a scheduled listing goes live.
    #[serde(default)]
    pub starts_at: Option<String>,
    pub error: Option<String>,
}

/// Everything the detail panel shows about one item.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDetail {
    #[serde(flatten)]
    pub summary: ItemSummary,
    pub event_id: String,
    pub preview_path: Option<String>,
    pub back_preview_path: Option<String>,
    pub recognition: Option<Value>,
    pub grading: Option<Value>,
    pub grading_images: Vec<String>,
    pub calls: i64,
    /// Tokens LLM services read and wrote for the card, all its analyses together.
    #[serde(default)]
    pub input_tokens: i64,
    #[serde(default)]
    pub output_tokens: i64,
    pub analyzed_at: Option<String>,
    /// The row's id in Cards Cloud, once known.
    pub remote_id: Option<String>,
    pub ebay_sku: Option<String>,
    pub ebay_offer_id: Option<String>,
    /// The card's pictures uploaded to eBay.
    pub ebay_images: Vec<String>,
    /// The card's pictures on the public image host (Whatnot export).
    pub hosted_images: Vec<String>,
    /// Its crop job's result (`{"endpoint": "crop_level", "response": …}`) and the cropped pictures saved.
    pub crop: Option<Value>,
    pub crop_images: Vec<String>,
    /// Its active eBay listings, once searched.
    pub market: Option<EbayMarket>,
    /// Why the AI agent that priced the card chose its price.
    pub price_note: Option<String>,
}

/// Cards analysed on one local day (`YYYY-MM-DD`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayCount {
    pub date: String,
    pub cards: u32,
    /// Paid Ximilar API calls of the cards analysed that day.
    pub calls: u32,
}

/// The currency prices are in unless they say otherwise: Ximilar's, and every price before currencies were kept.
pub const USD: &str = "USD";

fn usd() -> String {
    USD.into()
}

fn us_site() -> String {
    "EBAY_US".into()
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// The derived images of a new item, or why they couldn't be made.
#[derive(Debug, Clone, Default)]
pub struct ItemImages {
    pub thumb: Option<String>,
    pub preview: Option<String>,
    pub back_preview: Option<String>,
    pub error: Option<String>,
}

/// A conversation of the Chat page, as its table lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chat {
    pub id: String,
    /// The start of its first message.
    pub title: String,
    pub service: LlmService,
    /// The service's model, which a conversation keeps: a reply is only good to the model that gave it.
    pub model: String,
    pub created_at: String,
    pub updated_at: String,
    /// What its requests took, every step of every answer.
    pub input_tokens: i64,
    pub output_tokens: i64,
    /// How many messages the user wrote.
    pub questions: i64,
}

/// Something said in a conversation as it is stored (`chat_messages`): `crate::chat` knows what the kinds hold.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatRow {
    pub id: i64,
    pub kind: String,
    pub body: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_task_grades_its_own_way() {
        let with = |task, grading| {
            SessionOptions {
                task,
                grading,
                ..SessionOptions::default()
            }
            .grading_mode()
        };
        assert_eq!(with(Task::Identify, GradingMode::Off), GradingMode::Off);
        assert_eq!(
            with(Task::Identify, GradingMode::Condition),
            GradingMode::Condition
        );
        assert_eq!(with(Task::Grade, GradingMode::Off), GradingMode::Grade);
        assert_eq!(
            with(Task::Grade, GradingMode::Condition),
            GradingMode::Grade
        );
        assert_eq!(
            with(Task::Grade, GradingMode::Centering),
            GradingMode::Centering
        );
        assert_eq!(
            with(Task::Condition, GradingMode::Grade),
            GradingMode::Condition
        );
        assert_eq!(with(Task::Crop, GradingMode::Grade), GradingMode::Off);
    }

    #[test]
    fn each_task_has_its_stages() {
        use Stage::*;
        let with = |task, grading, save_crops| {
            SessionOptions {
                task,
                grading,
                save_crops,
                ..SessionOptions::default()
            }
            .stages()
        };
        assert_eq!(with(Task::Identify, GradingMode::Off, false), [Identify]);
        assert_eq!(
            with(Task::Identify, GradingMode::Grade, true),
            [Identify, Grade, Crop]
        );
        assert_eq!(with(Task::Grade, GradingMode::Off, false), [Grade]);
        assert_eq!(with(Task::Condition, GradingMode::Off, true), [Grade, Crop]);
        assert_eq!(with(Task::Crop, GradingMode::Grade, false), [Crop]);
        let priced = |prices| SessionOptions {
            prices: Some(prices),
            grading: GradingMode::Grade,
            ..SessionOptions::default()
        };
        assert_eq!(priced(Prices::Ebay).stages(), [Identify, Price, Grade]);
        assert_eq!(
            priced(Prices::Ximilar).stages(),
            [Identify, Grade],
            "Ximilar's prices come with its identification"
        );
        let o = SessionOptions::default();
        assert_eq!(o.resume(&[Identify, Price, Grade], Price), 1);
        assert_eq!(
            o.resume(&[Identify, Grade], Price),
            1,
            "prices dropped since"
        );
        assert_eq!(Stage::find("price"), Some(Price));

        // A card owing a stage goes on there; when the options dropped the stage since, at the next one left.
        assert_eq!(o.resume(&[Identify, Grade, Crop], Grade), 1);
        assert_eq!(o.resume(&[Identify, Crop], Grade), 1);
        assert_eq!(o.resume(&[Crop], Crop), 0);
        assert_eq!(o.resume(&[Identify], Crop), 1, "nothing left to do");
    }

    /// A pass takes a card's stages by how long each may hold it up: identified first, then what answers at
    /// once, then the local model's work, then what waits for an AI agent.
    #[test]
    fn a_pass_takes_the_quick_stages_before_the_slow_ones() {
        use Stage::*;
        let all = |prices, grade_engine, crop_engine| SessionOptions {
            prices: Some(prices),
            grading: GradingMode::Grade,
            grade_engine: Some(grade_engine),
            save_crops: true,
            crop_engine: Some(crop_engine),
            ..SessionOptions::default()
        };
        // All by Ximilar and eBay: the order they are listed in.
        let quick = all(Prices::Ebay, Engine::Ximilar, Engine::Ximilar);
        assert_eq!(quick.pass(), [Identify, Price, Grade, Crop]);
        assert_eq!(quick.pass(), quick.stages());
        // A price that waits for an agent comes last: the grade and the crop don't wait for it.
        let agent_prices = all(Prices::EbayAgent, Engine::Ximilar, Engine::Ximilar);
        assert_eq!(agent_prices.pass(), [Identify, Grade, Crop, Price]);
        assert_eq!(agent_prices.stages(), [Identify, Price, Grade, Crop]);
        // The local model's listings after Ximilar's grade, before the corners an agent finds.
        let mixed = all(Prices::EbayLocal, Engine::Ximilar, Engine::Agent);
        assert_eq!(mixed.pass(), [Identify, Grade, Price, Crop]);
        let local = all(Prices::Ebay, Engine::Local, Engine::Ximilar);
        assert_eq!(local.pass(), [Identify, Price, Crop, Grade]);
        // A grade that waits for an agent doesn't hold up the crop, and comes after the local model's price.
        let agent_grades = all(Prices::EbayLocal, Engine::Agent, Engine::Ximilar);
        assert_eq!(agent_grades.pass(), [Identify, Crop, Price, Grade]);
        // An LLM service answers in seconds: before the local model, after what answers at once.
        let by_llm = all(Prices::EbayLocal, Engine::Llm, Engine::Ximilar);
        assert_eq!(by_llm.pass(), [Identify, Crop, Grade, Price]);
        // All three by the agent: priced, graded and cropped in the order they are listed in.
        let all_by_agent = all(Prices::Agent, Engine::Agent, Engine::Agent);
        assert_eq!(all_by_agent.pass(), all_by_agent.stages());
        // Identifying is first even when an agent does it.
        let by_agent = SessionOptions {
            engine: Engine::Agent,
            ..all(Prices::Ebay, Engine::Ximilar, Engine::Ximilar)
        };
        assert_eq!(by_agent.pass()[0], Identify);

        // A card goes on at the stage it owes, in that order.
        let pass = agent_prices.pass();
        assert_eq!(agent_prices.resume(&pass, Crop), 2);
        assert_eq!(agent_prices.resume(&pass, Price), 3);
        // The options dropped the crops since: what would have followed them is the price.
        let dropped = SessionOptions {
            save_crops: false,
            ..agent_prices.clone()
        };
        assert_eq!(dropped.pass(), [Identify, Grade, Price]);
        assert_eq!(dropped.resume(&dropped.pass(), Crop), 2);
        // Prices added to finished cards alone (`only_stages`): nothing left once they are dropped.
        assert_eq!(agent_prices.resume(&[Grade], Price), 1);
    }

    /// What a session's options mean is written twice, here and in `src/lib/format.ts` (`gradingOf`, `usesApi`,
    /// `agentOf`, `cropsOf`, `cropEngineOf`). Both are checked against the same cases, so neither drifts from the other.
    #[test]
    fn options_mean_what_the_shared_cases_say() {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Case {
            options: SessionOptions,
            grading_mode: GradingMode,
            uses_api: bool,
            agent: bool,
            crops: bool,
            grade_engine: Engine,
            crop_engine: Engine,
            prices: Prices,
            stages: Vec<Stage>,
            writes_titles: bool,
            uses_llm: bool,
        }
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../../src/lib/session-options.cases.json")).unwrap();
        assert!(cases.len() > 10);
        for case in cases {
            let o = &case.options;
            let what = format!(
                "{:?} by {:?}, grading {:?} by {:?}, prices {:?}, crops {} by {:?}, sync {}",
                o.task,
                o.engine,
                o.grading,
                o.grade_engine,
                o.prices,
                o.save_crops,
                o.crop_engine,
                o.sync_remote
            );
            assert_eq!(o.grading_mode(), case.grading_mode, "{what}");
            assert_eq!(o.uses_api(), case.uses_api, "{what}");
            assert_eq!(o.agent(), case.agent, "{what}");
            assert_eq!(o.crops(), case.crops, "{what}");
            assert_eq!(o.grade_engine(), case.grade_engine, "{what}");
            assert_eq!(o.crop_engine(), case.crop_engine, "{what}");
            assert_eq!(o.prices(), case.prices, "{what}");
            assert_eq!(o.stages(), case.stages, "{what}");
            assert_eq!(o.writes_titles(), case.writes_titles, "{what}");
            assert_eq!(o.uses_llm(), case.uses_llm, "{what}");
        }
    }

    #[test]
    fn what_needs_the_api() {
        let with = |engine, grading, save_crops| SessionOptions {
            engine,
            grading,
            save_crops,
            ..SessionOptions::default()
        };
        assert!(with(Engine::Ximilar, GradingMode::Off, false).uses_api());
        assert!(!with(Engine::Local, GradingMode::Grade, false).uses_api());
        assert!(!with(Engine::Agent, GradingMode::Off, false).uses_api());
        // The agent identifies; Ximilar grades and crops.
        assert!(with(Engine::Agent, GradingMode::Grade, false).uses_api());
        assert!(with(Engine::Agent, GradingMode::Off, true).uses_api());
        let grade_only = SessionOptions {
            task: Task::Grade,
            ..with(Engine::Agent, GradingMode::Off, false)
        };
        assert!(!grade_only.agent());
        assert!(grade_only.uses_api());

        // Each task by its own engine: identified by Ximilar and graded here, or the other way round.
        let mixed = |engine, grade_engine| SessionOptions {
            grade_engine: Some(grade_engine),
            ..with(engine, GradingMode::Grade, false)
        };
        let ximilar_then_local = mixed(Engine::Ximilar, Engine::Local);
        assert!(ximilar_then_local.grades_locally() && !ximilar_then_local.identifies_locally());
        assert!(ximilar_then_local.uses_api() && ximilar_then_local.uses_local());
        let local_then_ximilar = mixed(Engine::Local, Engine::Ximilar);
        assert!(local_then_ximilar.identifies_locally() && !local_then_ximilar.grades_locally());
        assert!(local_then_ximilar.uses_api());
        assert!(!mixed(Engine::Local, Engine::Local).uses_api());
        let by_agent = mixed(Engine::Agent, Engine::Agent);
        assert!(by_agent.grades_by_agent() && !by_agent.grades_locally());
        assert!(!by_agent.uses_api() && !by_agent.uses_local());
        assert!(mixed(Engine::Ximilar, Engine::Agent).uses_api());
        assert_eq!(
            with(Engine::Agent, GradingMode::Grade, false).grade_engine(),
            Engine::Ximilar,
            "a session from before agents graded"
        );
        let graded_only = SessionOptions {
            task: Task::Grade,
            ..by_agent.clone()
        };
        assert!(graded_only.grades_by_agent() && !graded_only.agent());
        assert!(!graded_only.uses_api());
        // No grading: the grade engine means nothing.
        let ungraded = SessionOptions {
            grading: GradingMode::Off,
            ..by_agent
        };
        assert!(!ungraded.grades_by_agent() && !ungraded.grades_by_ximilar());
        let agent_prices = SessionOptions {
            prices: Some(Prices::Agent),
            ..with(Engine::Local, GradingMode::Off, false)
        };
        assert!(
            agent_prices.prices_by_agent() && !agent_prices.agent() && !agent_prices.uses_api()
        );
        assert!(!agent_prices.uses_ebay() && !agent_prices.agent_picks_listings());
        // eBay's listings, with the local model or an agent saying which are the card.
        let picked_here = SessionOptions {
            prices: Some(Prices::EbayLocal),
            ..with(Engine::Agent, GradingMode::Off, false)
        };
        assert!(
            picked_here.uses_ebay() && picked_here.uses_local() && picked_here.prices_locally()
        );
        assert!(!picked_here.prices_by_agent() && !picked_here.uses_api());
        let picked_by_agent = SessionOptions {
            prices: Some(Prices::EbayAgent),
            ..picked_here.clone()
        };
        assert!(picked_by_agent.uses_ebay() && !picked_by_agent.uses_local());
        assert!(picked_by_agent.prices_by_agent() && picked_by_agent.agent_picks_listings());
        assert_eq!(
            picked_by_agent.stages(),
            vec![Stage::Identify, Stage::Price]
        );

        // Crops are Ximilar's unless they say otherwise, whatever identifies; cut here, they need no token.
        let crops = |engine, crop_engine| SessionOptions {
            crop_engine,
            ..with(engine, GradingMode::Off, true)
        };
        assert!(crops(Engine::Local, None).crops_by_ximilar());
        let cut_here = crops(Engine::Local, Some(Engine::Local));
        assert!(cut_here.crops_locally() && cut_here.uses_local() && !cut_here.uses_api());
        let by_agent = crops(Engine::Local, Some(Engine::Agent));
        assert!(by_agent.crops_by_agent() && !by_agent.agent());
        assert!(!by_agent.uses_api());
        assert!(crops(Engine::Ximilar, Some(Engine::Agent)).uses_api());
        let crop_only = SessionOptions {
            task: Task::Crop,
            ..crops(Engine::Ximilar, Some(Engine::Agent))
        };
        assert!(crop_only.crops_by_agent() && !crop_only.uses_api());
        // No crops: the crop engine means nothing.
        let none = SessionOptions {
            crop_engine: Some(Engine::Local),
            ..with(Engine::Ximilar, GradingMode::Off, false)
        };
        assert!(!none.uses_local() && !none.crops_locally());
    }
}
