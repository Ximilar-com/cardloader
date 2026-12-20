//! A card as an eBay listing: category, condition (graded slabs carry eBay's grader/grade descriptors),
//! title, item specifics, and the inventory item and offer the Inventory API takes.
//!
//! Trading cards go to CCG Individual Cards (183454), sports cards to Sports Trading Card Singles
//! (261328), comics to Comics & Graphic Novels (259104), the same ids on every site. A card is "Graded" only when it
//! is in a slab whose label was read — Ximilar's own grade estimates a condition, it isn't a professional grade.
//! Item specifics and the description are in the selling site's language (`sites::Words`).

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::ebay::sites::{site_of, Site, Words};
use crate::ebay::title;
pub use crate::model::CardCondition;
use crate::model::{
    EbayListing, EbayStatus, ItemDetail, ItemSummary, SlabLabel, TitleField, TitleTemplate,
};
use crate::settings::EbaySettings;
use crate::ximilar::recognition::{SPORTS, TCG_GAMES};

/// The Inventory API's bulk calls take at most this many.
pub const MAX_BATCH: usize = 25;
pub const MAX_TITLE: usize = 80;
const MAX_ASPECT: usize = 65;
/// eBay's limit for a condition description.
pub const MAX_CONDITION_NOTE: usize = 1000;
const MAX_SKU: usize = 50;
/// eBay's limit for an inventory item's description, its markup included.
pub const MAX_DESCRIPTION: usize = 4000;
/// The most a description of the seller's own may be as it is typed: what it becomes has to fit eBay's limit.
pub const MAX_DESCRIPTION_TEMPLATE: usize = 3000;
/// What a description of the seller's calls Cardloader's own.
const DETAILS: &str = "{details}";
const MAX_CERT: usize = 30;

/// What a listing setup still lacks, if anything.
pub fn setup_missing(cfg: &EbaySettings) -> Option<&'static str> {
    if cfg.fulfillment_policy_id.is_empty()
        || cfg.payment_policy_id.is_empty()
        || cfg.return_policy_id.is_empty()
    {
        Some("choose your shipping, payment and return policies in Settings → Selling")
    } else if cfg.location_key.is_empty() {
        Some("choose the location cards ship from in Settings → Selling")
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Tcg,
    Sport,
    /// A single comic issue.
    Comic,
}

impl Kind {
    /// By the card's type as identified, else by its game or sport: a slab's label names neither category.
    pub fn of(item: &ItemSummary) -> Option<Kind> {
        if let Some(kind) = item.id_type.as_deref().and_then(Kind::of_type) {
            return Some(kind);
        }
        let sub = item.card.subcategory.as_str();
        if TCG_GAMES.iter().any(|g| g.eq_ignore_ascii_case(sub)) {
            Some(Kind::Tcg)
        } else if SPORTS.iter().any(|s| s.eq_ignore_ascii_case(sub)) {
            Some(Kind::Sport)
        } else if sub.eq_ignore_ascii_case("comics") {
            Some(Kind::Comic)
        } else {
            None
        }
    }

    /// By the type a card was identified as.
    pub fn of_type(id_type: &str) -> Option<Kind> {
        match id_type {
            "tcg" => Some(Kind::Tcg),
            "sport" => Some(Kind::Sport),
            "comics" => Some(Kind::Comic),
            _ => None,
        }
    }

    /// The category a listing goes in (every site has it).
    pub fn category(self) -> &'static str {
        match self {
            Kind::Tcg => "183454",
            Kind::Sport => "261328",
            Kind::Comic => "259104",
        }
    }

    /// EBAY_US's category a price search looks in: comics in all of Comic Books & Memorabilia.
    pub fn search_category(self) -> &'static str {
        match self {
            Kind::Comic => "63",
            kind => kind.category(),
        }
    }

    pub fn category_name(self) -> &'static str {
        match self {
            Kind::Tcg => "CCG Individual Cards",
            Kind::Sport => "Sports Trading Card Singles",
            Kind::Comic => "Comics & Graphic Novels",
        }
    }

    /// Descriptor 40001 (Card Condition): the value ids differ between the two card categories; comics have none.
    fn condition_value(self, condition: CardCondition) -> Option<&'static str> {
        Some(match (self, condition) {
            (Kind::Comic, _) => return None,
            (_, CardCondition::NearMint) => "400010",
            (Kind::Tcg, CardCondition::Excellent) => "400015",
            (Kind::Tcg, CardCondition::VeryGood) => "400016",
            (Kind::Tcg, CardCondition::Poor) => "400017",
            (Kind::Sport, CardCondition::Excellent) => "400011",
            (Kind::Sport, CardCondition::VeryGood) => "400012",
            (Kind::Sport, CardCondition::Poor) => "400013",
        })
    }
}

/// Descriptor 27501 (Professional Grader) values; some graders exist in one category only.
const GRADERS: &[(&str, &str)] = &[
    ("PSA", "275010"),
    ("BCCG", "275011"),
    ("BVG", "275012"),
    ("BGS", "275013"),
    ("CSG", "275014"),
    ("CGC", "275015"),
    ("SGC", "275016"),
    ("KSA", "275017"),
    ("GMA", "275018"),
    ("HGA", "275019"),
    ("ISA", "2750110"),
    ("PCA", "2750111"),
    ("GSG", "2750112"),
    ("PGS", "2750113"),
    ("MNT", "2750114"),
    ("TAG", "2750115"),
    ("RARE", "2750116"),
    ("RCG", "2750117"),
    ("PCG", "2750118"),
    ("ACE", "2750119"),
    ("CGA", "2750120"),
    ("TCG", "2750121"),
    ("ARK", "2750122"),
];
const OTHER_GRADER: &str = "2750123";
const SPORTS_ONLY_GRADERS: &[&str] = &["CSG"];
const TCG_ONLY_GRADERS: &[&str] = &["PCA", "PCG", "ACE", "TCG", "ARK"];
const AUTHENTIC_GRADE: &str = "2750219";

/// A slabbed card's grading, as eBay's condition descriptors.
#[derive(Debug, Clone, PartialEq)]
pub struct Graded {
    pub grader: String,
    pub grader_id: &'static str,
    /// "9.5", or "Authentic".
    pub grade: String,
    pub grade_id: String,
    pub certificate: String,
}

/// What a card would be listed as.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    pub kind: Kind,
    pub graded: Option<Graded>,
    pub title: String,
    /// The title is the card's own (`ItemSummary::title`), not a template's.
    pub custom: bool,
    /// The title its template makes, whether or not the card has its own.
    pub automatic: String,
    /// The template that made `automatic`; empty = the built-in one.
    pub template: String,
    /// Parts the card has that didn't fit into `automatic`.
    pub left_out: Vec<TitleField>,
}

impl Listing {
    pub fn condition_label(&self) -> String {
        match &self.graded {
            Some(g) => format!("Graded · {} {}", g.grader, g.grade),
            None => "Ungraded".into(),
        }
    }
}

/// How the card would be listed, or why it can't be. `titles`: the user's title templates
/// (`Settings::titles`).
pub fn plan(item: &ItemSummary, titles: &[TitleTemplate]) -> Result<Listing, String> {
    if item.card.name.trim().is_empty() {
        return Err("the card isn't identified".into());
    }
    let kind = kind(item)?;
    let graded = graded(item, kind)?;
    let made = title::compose(&item.card, kind, graded.as_ref(), titles, MAX_TITLE);
    let own = clip(&item.title, MAX_TITLE);
    Ok(Listing {
        kind,
        graded,
        custom: !own.is_empty(),
        title: if own.is_empty() {
            made.text.clone()
        } else {
            own
        },
        automatic: made.text,
        template: made.template,
        left_out: made.left_out,
    })
}

pub fn kind(item: &ItemSummary) -> Result<Kind, String> {
    Kind::of(item).ok_or_else(|| {
        "unknown card type (only trading cards, sports cards and comics are listed)".into()
    })
}

fn graded(item: &ItemSummary, kind: Kind) -> Result<Option<Graded>, String> {
    read_slab(item.slab.as_ref(), kind)
}

/// What a slab's label says of the card, or why it can't be listed as graded.
pub fn read_slab(slab: Option<&SlabLabel>, kind: Kind) -> Result<Option<Graded>, String> {
    let Some(slab) = slab.filter(|s| !s.company.trim().is_empty() || !s.grade.trim().is_empty())
    else {
        return Ok(None);
    };
    let company: String = slab
        .company
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase();
    let company = if company == "BECKETT" {
        "BGS".to_string()
    } else {
        company
    };
    let grader = if company.is_empty() {
        "Graded".to_string()
    } else {
        company.clone()
    };
    let certificate: String = slab.certificate.trim().chars().take(MAX_CERT).collect();
    // A comic's grade goes in item specifics, not descriptors, and keeps its tenths: CGC 9.8 is no 10.
    if kind == Kind::Comic {
        let Some(grade) = comic_grade(&slab.grade) else {
            return Err("the slab's grade couldn't be read".into());
        };
        return Ok(Some(Graded {
            grader,
            grader_id: "",
            grade: format_grade(grade),
            grade_id: String::new(),
            certificate,
        }));
    }
    let only_elsewhere = match kind {
        Kind::Tcg => SPORTS_ONLY_GRADERS.contains(&company.as_str()),
        Kind::Sport => TCG_ONLY_GRADERS.contains(&company.as_str()),
        Kind::Comic => false,
    };
    let grader_id = GRADERS
        .iter()
        .find(|(name, _)| *name == company && !only_elsewhere)
        .map(|(_, id)| *id)
        .unwrap_or(OTHER_GRADER);
    let (grade, grade_id) = match grade_number(&slab.grade) {
        Some(g) => (
            format_grade(g),
            // 10 → 275020, 9.5 → 275021 … 1 → 2750218.
            format!("27502{}", ((10.0 - g) * 2.0).round() as u32),
        ),
        None if slab.grade.to_ascii_lowercase().contains("auth") => {
            ("Authentic".to_string(), AUTHENTIC_GRADE.to_string())
        }
        None => return Err("the slab's grade couldn't be read".into()),
    };
    Ok(Some(Graded {
        grader,
        grader_id,
        grade,
        grade_id,
        certificate,
    }))
}

/// The last number on a slab's grade ("GEM MT 10" → 10).
fn last_number(text: &str) -> Option<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|part| part.trim_matches('.').parse::<f64>().ok())
        .next_back()
}

/// A card's grade to the nearest half, within 1–10.
fn grade_number(text: &str) -> Option<f64> {
    let grade = (last_number(text)? * 2.0).round() / 2.0;
    (1.0..=10.0).contains(&grade).then_some(grade)
}

/// A comic's grade to the tenth, within 0.5–10 (CGC 9.8, 1.8).
fn comic_grade(text: &str) -> Option<f64> {
    let grade = (last_number(text)? * 10.0).round() / 10.0;
    (0.5..=10.0).contains(&grade).then_some(grade)
}

fn format_grade(grade: f64) -> String {
    if grade.fract() == 0.0 {
        format!("{grade:.0}")
    } else {
        format!("{grade:.1}")
    }
}

/// How sellers write a game in titles.
pub(crate) fn title_game(game: &str) -> &str {
    match game {
        "Magic The Gathering" => "MTG",
        "YuGiOh!" => "Yu-Gi-Oh!",
        "Lotr" => "LOTR",
        other => other,
    }
}

pub(crate) fn clip_words(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out = String::new();
    for word in text.split_whitespace() {
        let next = if out.is_empty() {
            word.to_string()
        } else {
            format!("{out} {word}")
        };
        if next.chars().count() > limit {
            break;
        }
        out = next;
    }
    if out.is_empty() {
        text.chars().take(limit).collect()
    } else {
        out
    }
}

fn clip(text: &str, limit: usize) -> String {
    text.trim().chars().take(limit).collect()
}

/// Item specifics in the site's language. A card's grade and certification go in condition descriptors, not here
/// (eBay retired those); a comic's stay here, as comics have no descriptors. The year is the only one of them eBay
/// reads as a number (`year_made`); a sports card's season has a specific of its own.
pub fn aspects(item: &ItemSummary, listing: &Listing, words: &Words) -> Map<String, Value> {
    specifics(item, listing, words)
        .into_iter()
        .map(|(name, value)| (name, json!([value])))
        .collect()
}

/// The item specifics a listing gets, by name, in the order a seller reads them: those with a value, each cut
/// to what eBay takes.
pub fn specifics(item: &ItemSummary, listing: &Listing, words: &Words) -> Vec<(String, String)> {
    let card = &item.card;
    let w = words;
    let pairs: Vec<(&str, String)> = match listing.kind {
        Kind::Tcg => vec![
            (w.game, w.game_value(&card.subcategory)),
            (w.card_name, card.name.clone()),
            (w.set, card.set_name.clone()),
            (w.card_number, card.card_number.clone()),
            (w.year, year_made(&card.year)),
        ]
        .into_iter()
        .chain(about_the_card(item, w))
        .collect(),
        Kind::Sport => vec![
            (w.sport, w.sport_value(&card.subcategory)),
            (w.player, card.name.clone()),
            (w.set, card.set_name.clone()),
            (w.card_number, card.card_number.clone()),
            (w.year, year_made(&card.year)),
            (w.season, season_of(&card.year).unwrap_or_default()),
        ]
        .into_iter()
        .chain(about_the_card(item, w))
        .collect(),
        Kind::Comic => {
            let year = year_of(&card.year);
            let era = year
                .parse()
                .ok()
                .and_then(|y| w.era_of(y))
                .unwrap_or_default();
            let mut pairs = vec![
                (w.series, card.name.clone()),
                (w.issue, card.card_number.clone()),
                (w.publisher, card.set_name.clone()),
                (w.publication_year, year.clone()),
                (w.era, era.to_string()),
            ];
            if let Some(g) = &listing.graded {
                let grade = g.grade.parse().ok().and_then(|n| w.grade_of(n));
                pairs.extend([
                    (w.grader, comic_grader(&g.grader)),
                    (w.grade, grade.unwrap_or_default().to_string()),
                    (w.certificate, g.certificate.clone()),
                ]);
            }
            pairs
        }
    };
    pairs
        .into_iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| (k.to_string(), clip(&v, MAX_ASPECT)))
        .collect()
}

/// What trading and sports cards say of the card itself, beyond which card it is: who made it (its `brand`), and
/// what the seller chose for the listing (`ListingPlan`): its language and country of origin in the site's
/// words for their codes, whether it is signed (its features say so too) and whether it is vintage. A part
/// nobody gave is left out, never guessed. Comics get none: their category's names weren't read from eBay.
fn about_the_card(item: &ItemSummary, w: &Words) -> Vec<(&'static str, String)> {
    let plan = &item.listing_plan;
    let said = |yes: bool| w.yes_no(yes).to_string();
    let signed = plan
        .autographed
        .or_else(|| title::autographed(&item.card).then_some(true));
    vec![
        (w.manufacturer, item.card.brand.clone()),
        (
            w.language,
            w.language_of(&plan.language).unwrap_or_default().into(),
        ),
        (
            w.country,
            w.country_of(&plan.country).unwrap_or_default().into(),
        ),
        (w.autographed, signed.map(said).unwrap_or_default()),
        (w.vintage, plan.vintage.map(said).unwrap_or_default()),
    ]
}

/// A card's year as eBay's "Year Manufactured" takes it. That is a whole number on every site, and a listing
/// with anything else there isn't published ("Herstellungsjahr enthält einen ungültigen Wert"), so a season is
/// the year it starts in ("2022-23" → 2022) and a year that can't be read is left out.
fn year_made(year: &str) -> String {
    year.split(|c: char| !c.is_ascii_digit())
        .find(|d| d.len() == 4)
        .unwrap_or_default()
        .to_string()
}

/// The season a sports card's year names, as eBay's "Season" lists them: "2022-23" (also of "2022/2023").
/// A single year is no season here: a card of 2022 may be of the 2022-23 one.
fn season_of(year: &str) -> Option<String> {
    let mut parts = year
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty());
    let (first, second) = (parts.next()?, parts.next()?);
    if parts.next().is_some() || first.len() != 4 || !matches!(second.len(), 2 | 4) {
        return None;
    }
    let start: u32 = first.parse().ok()?;
    let end = &second[second.len() - 2..];
    // The year after, not a print run or a number that happens to follow the year.
    (end.parse::<u32>().ok()? == (start + 1) % 100).then(|| format!("{first}-{end}"))
}

/// The four digits of a year in a comic's cover date ("August 1976"), else the date as it is.
pub(crate) fn year_of(date: &str) -> String {
    date.split(|c: char| !c.is_ascii_digit())
        .find(|d| d.len() == 4)
        .map(str::to_string)
        .unwrap_or_else(|| date.trim().to_string())
}

/// How eBay names a comic grader.
fn comic_grader(grader: &str) -> String {
    match grader {
        "CGC" => "Certified Guaranty Company (CGC)",
        "CBCS" => "Comic Book Certification Service (CBCS)",
        "PGX" => "Professional Grading Experts (PGX)",
        "PSA" => "Professional Sports Authenticator (PSA)",
        other => other,
    }
    .to_string()
}

/// eBay's condition and its descriptors (none for a comic).
pub fn condition(listing: &Listing, ungraded: CardCondition) -> (&'static str, Value) {
    if listing.kind == Kind::Comic {
        let condition = match &listing.graded {
            Some(g) => match g.grade.parse::<f64>().unwrap_or(0.0) {
                g if g >= 9.0 => "LIKE_NEW",
                g if g >= 6.0 => "USED_VERY_GOOD",
                g if g >= 3.0 => "USED_GOOD",
                _ => "USED_ACCEPTABLE",
            },
            None => match ungraded {
                CardCondition::NearMint => "LIKE_NEW",
                CardCondition::Excellent => "USED_VERY_GOOD",
                CardCondition::VeryGood => "USED_GOOD",
                CardCondition::Poor => "USED_ACCEPTABLE",
            },
        };
        return (condition, json!([]));
    }
    match &listing.graded {
        Some(g) => {
            let mut descriptors = vec![
                json!({"name": "27501", "values": [g.grader_id]}),
                json!({"name": "27502", "values": [g.grade_id]}),
            ];
            if !g.certificate.is_empty() {
                descriptors.push(json!({"name": "27503", "additionalInfo": g.certificate}));
            }
            ("LIKE_NEW", Value::Array(descriptors))
        }
        None => (
            "USED_VERY_GOOD",
            json!([{"name": "40001", "values": [listing.kind.condition_value(ungraded).unwrap_or_default()]}]),
        ),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// What Cardloader's own description says of the card: each fact's name in the site's language, and the fact.
fn facts(item: &ItemSummary, listing: &Listing, words: &Words) -> Vec<(&'static str, String)> {
    let card = &item.card;
    let text = &words.text;
    let labels = if listing.kind == Kind::Comic {
        [text.publisher, text.issue, text.cover_date]
    } else {
        [text.set, text.number, text.year]
    };
    let mut facts: Vec<(&'static str, String)> = labels
        .into_iter()
        .zip([&card.set_name, &card.card_number, &card.year])
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(label, value)| (label, value.trim().to_string()))
        .collect();
    if let Some(g) = &listing.graded {
        let cert = if g.certificate.is_empty() {
            String::new()
        } else {
            format!(", {} {}", text.certificate, g.certificate)
        };
        facts.push((text.graded, format!("{} {}{cert}", g.grader, g.grade)));
    }
    facts
}

/// What the description ends with: the pictures show the very card.
fn closing(listing: &Listing, words: &Words) -> &'static str {
    match listing.kind {
        Kind::Comic => words.text.comic,
        _ => words.text.card,
    }
}

/// Cardloader's own description of a listing, in the site's language: its title, what is known of the card, and
/// that the pictures show the card sold.
pub fn description(item: &ItemSummary, listing: &Listing, words: &Words) -> String {
    let facts: String = facts(item, listing, words)
        .iter()
        .map(|(label, fact)| format!("<li>{label}: {}</li>", escape(fact)))
        .collect();
    format!(
        "<p><b>{}</b></p><ul>{facts}</ul><p>{}</p>",
        escape(&listing.title),
        closing(listing, words)
    )
}

/// The same as text, for a dialog to show.
fn description_text(item: &ItemSummary, listing: &Listing, words: &Words) -> String {
    let mut lines = vec![listing.title.clone()];
    lines.extend(
        facts(item, listing, words)
            .iter()
            .map(|(label, fact)| format!("• {label}: {fact}")),
    );
    lines.push(closing(listing, words).to_string());
    lines.join("\n")
}

/// The wording a card's description is written from: its listing's own, else the seller's for every listing
/// (Settings › Selling). Empty: Cardloader's description alone.
pub fn description_template<'a>(item: &'a ItemSummary, cfg: &'a EbaySettings) -> &'a str {
    match item.listing_plan.description.trim() {
        "" => cfg.description.trim(),
        own => own,
    }
}

/// A description of the seller's own as it is kept: its lines without the space at their ends, at most
/// `MAX_DESCRIPTION_TEMPLATE` characters.
pub fn own_description(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let text = lines.join("\n");
    text.trim().chars().take(MAX_DESCRIPTION_TEMPLATE).collect()
}

/// A part of a description written from the seller's wording.
enum Block {
    /// Cardloader's own description, where the wording says `{details}`.
    Details,
    /// A paragraph of the seller's, line by line.
    Lines(Vec<String>),
}

/// What a `{part}` of the seller's wording says of this card: a title template's part, the listing's
/// `{title}` or a slab's `{certificate}`. Nothing for a name no part has.
fn part(key: &str, item: &ItemSummary, listing: &Listing) -> String {
    let graded = listing.graded.as_ref();
    match key.to_ascii_lowercase().as_str() {
        "title" => listing.title.clone(),
        "certificate" => graded.map(|g| g.certificate.clone()).unwrap_or_default(),
        _ => TitleField::of_key(key)
            .map(|field| title::text_of(field, &item.card, listing.kind, graded))
            .unwrap_or_default(),
    }
}

/// A line of the seller's wording with its `{parts}` filled in. `None` when it names parts and the card has
/// none of them: "Set: {set}" says nothing of a card without a set.
fn filled(line: &str, item: &ItemSummary, listing: &Listing) -> Option<String> {
    let mut out = String::new();
    let (mut named, mut said) = (0, 0);
    let mut rest = line;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let key = after
            .find('}')
            .map(|end| &after[..end])
            .filter(|key| !key.is_empty() && key.chars().all(|c| c.is_ascii_alphabetic()));
        match key {
            Some(key) => {
                out.push_str(&rest[..open]);
                named += 1;
                let text = part(key, item, listing);
                if !text.is_empty() {
                    said += 1;
                    out.push_str(&text);
                }
                rest = &after[key.len() + 1..];
            }
            // A brace of the seller's own.
            None => {
                out.push_str(&rest[..=open]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (named == 0 || said > 0).then_some(out)
}

/// The seller's wording as paragraphs: a blank line starts a new one, and `{details}` is one of its own.
fn blocks(template: &str, item: &ItemSummary, listing: &Listing) -> Vec<Block> {
    fn close(lines: &mut Vec<String>, blocks: &mut Vec<Block>) {
        if !lines.is_empty() {
            blocks.push(Block::Lines(std::mem::take(lines)));
        }
    }
    let mut blocks = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for line in template.lines() {
        if line.trim().is_empty() {
            close(&mut lines, &mut blocks);
            continue;
        }
        // As in a title template, `{{details}}` reads as `{details}`.
        let line = line.replace("{{", "{").replace("}}", "}");
        let mut rest = line.as_str();
        loop {
            let details = rest.to_ascii_lowercase().find(DETAILS);
            let text = &rest[..details.unwrap_or(rest.len())];
            lines.extend(filled(text, item, listing).filter(|text| !text.is_empty()));
            let Some(at) = details else { break };
            close(&mut lines, &mut blocks);
            blocks.push(Block::Details);
            rest = &rest[at + DETAILS.len()..];
        }
    }
    close(&mut lines, &mut blocks);
    blocks
}

/// A listing's description as eBay is sent it: written from `template` (`description_template`), the seller's
/// text as plain text and Cardloader's own description where it says `{details}`. Without a wording, or when
/// one says nothing of this card, it is Cardloader's description alone, since eBay publishes no listing without.
pub fn described(item: &ItemSummary, listing: &Listing, words: &Words, template: &str) -> String {
    let said: String = blocks(template, item, listing)
        .iter()
        .map(|block| match block {
            Block::Details => description(item, listing, words),
            Block::Lines(lines) => {
                let lines: Vec<String> = lines.iter().map(|line| escape(line)).collect();
                format!("<p>{}</p>", lines.join("<br>"))
            }
        })
        .collect();
    match said.is_empty() {
        true => description(item, listing, words),
        false => said,
    }
}

/// The same as text, for a dialog to show: paragraphs apart, Cardloader's facts as lines.
pub fn described_text(
    item: &ItemSummary,
    listing: &Listing,
    words: &Words,
    template: &str,
) -> String {
    let said: Vec<String> = blocks(template, item, listing)
        .iter()
        .map(|block| match block {
            Block::Details => description_text(item, listing, words),
            Block::Lines(lines) => lines.join("\n"),
        })
        .collect();
    match said.is_empty() {
        true => description_text(item, listing, words),
        false => said.join("\n\n"),
    }
}

/// The card's SKU on a site: the session's and the card's ids (event ids repeat across sessions), and the site
/// unless it is ebay.com, since eBay offers one SKU on one site only.
pub fn sku(session_id: &str, event_id: &str, site: &Site) -> String {
    let alnum = |s: &str| -> String { s.chars().filter(char::is_ascii_alphanumeric).collect() };
    let session: String = alnum(session_id).chars().take(8).collect();
    let on = if site.is_us() {
        String::new()
    } else {
        format!(
            "{}-",
            site.id.trim_start_matches("EBAY_").to_ascii_lowercase()
        )
    };
    format!("cl-{session}-{on}{}", alnum(event_id))
        .chars()
        .take(MAX_SKU)
        .collect()
}

/// A label of the seller's own for a card's listing (eBay's SKU, its "custom label"), as it is kept: at most 50
/// characters of letters, digits, `-`, `_` and `.`, with a letter or digit among them. It is part of the
/// address the card's inventory item is reached at, so nothing that would mean another address. Empty: none.
pub fn own_sku(text: &str) -> Result<String, String> {
    let label = text.trim();
    if label.is_empty() {
        return Ok(String::new());
    }
    if label.chars().count() > MAX_SKU {
        return Err("a custom label (SKU) is at most 50 characters".into());
    }
    let plain = label
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    if !plain || !label.chars().any(|c| c.is_ascii_alphanumeric()) {
        return Err("a custom label (SKU) is made of letters, digits, - _ and .".into());
    }
    // A card whose own SKU that happens to be would be sent onto this one's listing without asking eBay.
    if label.to_ascii_lowercase().starts_with("cl-") {
        return Err("a custom label (SKU) can't start with cl-, as Cardloader's own do".into());
    }
    Ok(label.to_string())
}

/// The SKU a card's listing has on eBay, or gets there: the one its offer was made under (an offer keeps its
/// SKU), else the seller's own label for the card, else Cardloader's (`sku`).
pub fn sku_of(item: &ItemDetail, session_id: &str, site: &Site) -> String {
    let kept = item.ebay_offer_id.as_ref().and(item.ebay_sku.as_deref());
    label(
        kept,
        &item.summary.listing_plan.sku,
        session_id,
        &item.event_id,
        site,
    )
}

/// `sku_of` from its parts: `kept` is the SKU of the offer the card has, `own` the seller's label for it.
pub fn label(
    kept: Option<&str>,
    own: &str,
    session_id: &str,
    event_id: &str,
    site: &Site,
) -> String {
    match (kept.filter(|k| !k.is_empty()), own.trim()) {
        (Some(kept), _) => kept.to_string(),
        (None, "") => sku(session_id, event_id, site),
        (None, own) => own.to_string(),
    }
}

/// A `bulk_create_or_replace_inventory_item` request entry.
pub fn inventory_item(
    item: &ItemSummary,
    listing: &Listing,
    sku: &str,
    cfg: &EbaySettings,
    site: &Site,
    ungraded: CardCondition,
    images: &[String],
) -> Value {
    let (condition, descriptors) = condition(listing, ungraded);
    let mut body = json!({
        "sku": sku,
        "locale": site.locale,
        "product": {
            "title": listing.title,
            "description": described(item, listing, site.words, description_template(item, cfg)),
            "aspects": aspects(item, listing, site.words),
            "imageUrls": images,
        },
        "condition": condition,
        "conditionDescriptors": descriptors,
        "availability": {"shipToLocationAvailability": {"quantity": 1}},
    });
    // eBay takes a description of the condition only for used items, which an ungraded card is listed as; a
    // slab's condition is its grade.
    let note = clip(&item.listing_plan.condition_note, MAX_CONDITION_NOTE);
    if listing.graded.is_none() && !note.is_empty() {
        body["conditionDescription"] = json!(note);
    }
    body
}

/// An offer for one card on `site` at `price`, fixed price until it sells.
pub fn offer(
    item: &ItemSummary,
    listing: &Listing,
    sku: &str,
    cfg: &EbaySettings,
    site: &Site,
    price: f64,
) -> Value {
    let plan = &item.listing_plan;
    let money = |amount: f64| json!({"value": format!("{amount:.2}"), "currency": site.currency});
    let mut policies = json!({
        "fulfillmentPolicyId": plan.shipping_on(site.id).unwrap_or(&cfg.fulfillment_policy_id),
        "paymentPolicyId": cfg.payment_policy_id,
        "returnPolicyId": cfg.return_policy_id,
    });
    // Only where offers are taken: an update replaces the offer, so leaving the terms out ends them.
    if let Some((accept, decline)) = plan.offers_at(price) {
        let mut terms = json!({"bestOfferEnabled": true});
        if let Some(amount) = accept {
            terms["autoAcceptPrice"] = money(amount);
        }
        if let Some(amount) = decline {
            terms["autoDeclinePrice"] = money(amount);
        }
        policies["bestOfferTerms"] = terms;
    }
    json!({
        "sku": sku,
        "marketplaceId": site.id,
        "format": "FIXED_PRICE",
        "availableQuantity": 1,
        "categoryId": listing.kind.category(),
        "listingDescription": described(item, listing, site.words, description_template(item, cfg)),
        "listingDuration": "GTC",
        "listingPolicies": policies,
        "merchantLocationKey": cfg.location_key,
        "pricingSummary": {"price": money(price)},
    })
}

/// The price the card's listing is to have on `site`: the one asked for it, else its offer's, else the card's
/// own; each only when it is in the site's currency (the user sets a price there otherwise).
pub fn asking(item: &ItemSummary, site: &Site) -> Option<f64> {
    let offered = item.ebay.as_ref().filter(|e| e.currency == site.currency);
    item.listing_plan
        .price_in(site.currency)
        .or(offered.and_then(|e| e.price))
        .or(item.price_in(site.currency))
        .filter(|p| p.is_finite() && *p > 0.0)
        .map(|p| (p * 100.0).round() / 100.0)
}

/// The condition an ungraded card is listed in: the one chosen for it, else the first.
pub fn condition_of(item: &ItemSummary) -> CardCondition {
    item.listing_plan.condition().unwrap_or_default()
}

/// What a listing says, in a few characters: the inventory item and the offer eBay is sent for it, without what
/// is the card's and not the listing's wording (its SKU, its pictures). Kept when eBay takes the listing
/// (`items.ebay_sent`); a listing whose fingerprint is another now has changed since.
pub fn fingerprint(
    item: &ItemSummary,
    listing: &Listing,
    cfg: &EbaySettings,
    site: &Site,
    ungraded: CardCondition,
    price: f64,
) -> String {
    use sha2::{Digest, Sha256};
    let said = json!([
        inventory_item(item, listing, "", cfg, site, ungraded, &[]),
        offer(item, listing, "", cfg, site, price),
    ]);
    let digest = Sha256::digest(said.to_string().as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Whether the card's listing on eBay says something else than it would now: its title, item specifics,
/// condition, price or the policies it is sold under changed since eBay was sent it. Never for a listing
/// prepared before fingerprints were kept, one on another site than the one sold on (its policies aren't
/// `cfg`'s), a card that is no longer on eBay, or one that can't be listed.
pub fn changed(item: &ItemSummary, titles: &[TitleTemplate], cfg: &EbaySettings) -> bool {
    let (Some(sent), Some(on)) = (item.ebay_sent.as_deref(), item.ebay.as_ref()) else {
        return false;
    };
    let site = site_of(&cfg.marketplace);
    let listed = matches!(
        on.status,
        Some(EbayStatus::Draft | EbayStatus::Scheduled | EbayStatus::Listed)
    );
    if !listed || on.marketplace != site.id {
        return false;
    }
    match (plan(item, titles), asking(item, site)) {
        (Ok(listing), Some(price)) => {
            fingerprint(item, &listing, cfg, site, condition_of(item), price) != sent
        }
        _ => false,
    }
}

/// A listing's start as eBay's `listingStartDate` takes it: UTC, to the second.
pub fn start_date(start: chrono::DateTime<chrono::Utc>) -> String {
    start.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// The offer eBay returned, as an update that changes only when its listing starts (`None`: when it is
/// published). An update replaces the offer, so everything else eBay has of it goes back; what eBay adds when it
/// returns one isn't part of an update.
pub fn starting_at(mut offer: Value, start: Option<chrono::DateTime<chrono::Utc>>) -> Value {
    if let Some(fields) = offer.as_object_mut() {
        for added in [
            "offerId",
            "sku",
            "marketplaceId",
            "format",
            "status",
            "listing",
        ] {
            fields.remove(added);
        }
        fields.remove("listingStartDate");
        if let Some(start) = start {
            fields.insert("listingStartDate".into(), json!(start_date(start)));
        }
    }
    offer
}

/// A card as its eBay listing: a row of the "List on eBay" dialog, and of the Cards page's listings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub item_id: i64,
    pub seq: i64,
    pub thumb_path: Option<String>,
    pub title: String,
    /// The title is the card's own, not a template's.
    pub custom_title: bool,
    /// Parts the card has that didn't fit into the title.
    pub left_out: Vec<TitleField>,
    pub category: Option<String>,
    pub condition: Option<String>,
    /// The item specifics it gets, in `site`'s language.
    pub specifics: Vec<Specific>,
    /// The price it is offered at, else the card's own, in `currency`.
    pub price: Option<f64>,
    /// The site the listing is on, or would go to (`Site::id`).
    pub site: String,
    /// That site's currency: the price's.
    pub currency: String,
    /// The label (SKU) its listing has on eBay, or would get there (`label`). Empty until who knows the card's
    /// event id says it (`AppState::listing_previews`): a row doesn't carry that, and the files for other
    /// marketplaces have none.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sku: String,
    pub ebay: Option<EbayListing>,
    /// Its listing on eBay says something else than it would now (`changed`): publishing it, or preparing it
    /// again, updates eBay.
    pub changed: bool,
    /// An ungraded card (or comic): the condition chosen for it (a `CardCondition`), empty when none was, and
    /// it is listed in the first. `None`: graded, its condition is the slab's.
    pub ungraded: Option<String>,
    /// Why it can't be listed.
    pub problem: Option<String>,
}

/// One item specific of a listing.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Specific {
    pub name: String,
    pub value: String,
}

/// The site a card's listing is on: the one its offer was made on (an offer stays on its site), else `selling`.
pub fn site_for(item: &ItemSummary, selling: &'static Site) -> &'static Site {
    item.ebay
        .as_ref()
        .filter(|e| e.status.is_some())
        .map_or(selling, |e| site_of(&e.marketplace))
}

impl Preview {
    /// Whether the planned title is the card's own, and what didn't fit into it.
    pub fn titled(plan: &Result<Listing, String>) -> (bool, Vec<TitleField>) {
        match plan {
            Ok(p) if !p.custom => (false, p.left_out.clone()),
            Ok(_) => (true, Vec::new()),
            Err(_) => (false, Vec::new()),
        }
    }
}

/// How the card would be listed on `site`, under `cfg`'s policies. A price in another currency isn't one
/// there: the user sets it.
pub fn preview(
    item: &ItemSummary,
    titles: &[TitleTemplate],
    site: &Site,
    cfg: &EbaySettings,
) -> Preview {
    let planned = plan(item, titles);
    let (custom_title, left_out) = Preview::titled(&planned);
    let price = asking(item, site);
    Preview {
        item_id: item.id,
        seq: item.seq,
        thumb_path: item.thumb_path.clone(),
        title: planned
            .as_ref()
            .map(|l| l.title.clone())
            .unwrap_or_else(|_| item.card.full_name.clone()),
        custom_title,
        left_out,
        category: planned
            .as_ref()
            .ok()
            .map(|l| l.kind.category_name().to_string()),
        condition: planned.as_ref().ok().map(Listing::condition_label),
        specifics: planned.as_ref().map_or_else(
            |_| Vec::new(),
            |l| {
                specifics(item, l, site.words)
                    .into_iter()
                    .map(|(name, value)| Specific { name, value })
                    .collect()
            },
        ),
        price,
        site: site.id.to_string(),
        currency: site.currency.to_string(),
        sku: String::new(),
        ebay: item.ebay.clone(),
        changed: changed(item, titles, cfg),
        ungraded: match &planned {
            Ok(listing) if listing.graded.is_none() => Some(item.listing_plan.condition.clone()),
            _ => None,
        },
        problem: planned.err(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ebay::sites::US;
    use crate::model::{CardFields, ItemStatus, SlabLabel};

    /// Without templates of the user's, as most of these cards are listed.
    fn plan(item: &ItemSummary) -> Result<Listing, String> {
        super::plan(item, &[])
    }

    fn preview(item: &ItemSummary) -> Preview {
        super::preview(item, &[], US, &EbaySettings::default())
    }

    /// Item specifics on ebay.com.
    fn on_us(item: &ItemSummary, listing: &Listing) -> Map<String, Value> {
        super::aspects(item, listing, US.words)
    }

    fn card(id_type: &str, subcategory: &str, slab: Option<(&str, &str, &str)>) -> ItemSummary {
        ItemSummary {
            id: 1,
            session_id: "s".into(),
            seq: 1,
            status: ItemStatus::Done,
            front_path: "/a.jpg".into(),
            back_path: None,
            thumb_path: None,
            id_type: Some(id_type.into()),
            card: CardFields {
                name: "Charizard ex".into(),
                full_name: "Charizard ex OBF 125".into(),
                set_name: "Obsidian Flames".into(),
                set_code: "OBF".into(),
                card_number: "125".into(),
                year: "2023".into(),
                subcategory: subcategory.into(),
                ..Default::default()
            },
            confidence: Some("high".into()),
            distance: Some(0.2),
            price: Some(12.499),
            price_currency: "USD".into(),
            grade: Some(7.5),
            condition: None,
            slab: slab.map(|(company, grade, certificate)| SlabLabel {
                company: company.into(),
                grade: grade.into(),
                certificate: certificate.into(),
            }),
            error: None,
            synced: false,
            updated_at: String::new(),
            picked: false,
            edited: false,
            reviewed: false,
            agent_reviewed: false,
            review_note: String::new(),
            notes: String::new(),
            location: String::new(),
            collection: String::new(),
            location_id: None,
            collection_id: None,
            sold: None,
            title: String::new(),
            stage: None,
            ebay: None,
            listing_plan: Default::default(),
            ebay_sent: None,
            market_range: None,
        }
    }

    #[test]
    fn a_graded_slab_gets_grader_grade_and_certificate() {
        let item = card("tcg", "Pokemon", Some(("PSA", "GEM MT 9.5", "87654321")));
        let listing = plan(&item).unwrap();
        assert_eq!(
            listing.title,
            "2023 Pokemon Obsidian Flames Charizard ex #125 PSA 9.5"
        );
        let (condition, descriptors) = condition(&listing, CardCondition::Poor);
        assert_eq!(condition, "LIKE_NEW");
        assert_eq!(
            descriptors,
            json!([{"name": "27501", "values": ["275010"]}, {"name": "27502", "values": ["275021"]},
                   {"name": "27503", "additionalInfo": "87654321"}])
        );
        assert_eq!(listing.condition_label(), "Graded · PSA 9.5");

        let beckett = plan(&card("sport", "Baseball", Some(("Beckett", "10", "")))).unwrap();
        let g = beckett.graded.unwrap();
        assert_eq!((g.grader_id, g.grade_id.as_str()), ("275013", "275020"));
        let low = plan(&card("tcg", "Pokemon", Some(("CSG", "1", "")))).unwrap();
        let g = low.graded.unwrap();
        assert_eq!(
            (g.grader_id, g.grade_id.as_str()),
            (OTHER_GRADER, "2750218"),
            "CSG grades sports only"
        );
        let auth = plan(&card("tcg", "Pokemon", Some(("PSA", "Authentic", "")))).unwrap();
        assert_eq!(auth.graded.unwrap().grade_id, AUTHENTIC_GRADE);
        assert!(plan(&card("tcg", "Pokemon", Some(("PSA", "", "123")))).is_err());
    }

    #[test]
    fn the_year_is_a_number_and_a_season_goes_beside_it() {
        use crate::ebay::sites::site_of;
        // What ebay.de refused: "Herstellungsjahr enthält einen ungültigen Wert" for "2022-23".
        let mut depay = card("sport", "Soccer", None);
        depay.card.year = "2022-23".into();
        let listing = plan(&depay).unwrap();
        let de = super::aspects(&depay, &listing, site_of("EBAY_DE").words);
        assert_eq!(de["Herstellungsjahr"], json!(["2022"]));
        assert_eq!(de["Saison"], json!(["2022-23"]));
        let us = on_us(&depay, &listing);
        assert_eq!(us["Year Manufactured"], json!(["2022"]));
        assert_eq!(us["Season"], json!(["2022-23"]));

        // One year is the year and names no season; a trading card has no season at all.
        depay.card.year = "2014".into();
        let us = on_us(&depay, &plan(&depay).unwrap());
        assert_eq!(us["Year Manufactured"], json!(["2014"]));
        assert!(!us.contains_key("Season"));
        let mut tcg = card("tcg", "Pokemon", None);
        tcg.card.year = "1999-2000".into();
        let us = on_us(&tcg, &plan(&tcg).unwrap());
        assert_eq!(us["Year Manufactured"], json!(["1999"]));
        assert!(!us.contains_key("Season"));

        assert_eq!(year_made(" 2023 "), "2023");
        assert_eq!(year_made("c. 1986"), "1986");
        // Nothing eBay would take as a year: the listing goes without one instead of being refused.
        for unread in ["", "'23", "Topps", "86-87"] {
            assert_eq!(year_made(unread), "", "{unread}");
            tcg.card.year = unread.into();
            assert!(!on_us(&tcg, &plan(&tcg).unwrap()).contains_key("Year Manufactured"));
        }
        for (year, season) in [
            ("2022-23", Some("2022-23")),
            ("2022/2023", Some("2022-23")),
            ("1999-00", Some("1999-00")),
            ("1999–2000", Some("1999-00")),
            ("2022", None),
            ("2022-25", None),
            ("2022 /99", None),
            ("2022-23-24", None),
            ("", None),
        ] {
            assert_eq!(season_of(year).as_deref(), season, "{year}");
        }
    }

    #[test]
    fn ungraded_cards_get_their_categorys_condition_values() {
        let tcg = plan(&card("tcg", "Pokemon", None)).unwrap();
        assert_eq!(tcg.kind.category(), "183454");
        assert_eq!(
            condition(&tcg, CardCondition::Excellent),
            (
                "USED_VERY_GOOD",
                json!([{"name": "40001", "values": ["400015"]}])
            )
        );
        let sport = plan(&card("sport", "Baseball", None)).unwrap();
        assert_eq!(sport.kind.category(), "261328");
        assert_eq!(
            condition(&sport, CardCondition::Excellent).1[0]["values"][0],
            "400011"
        );
        assert_eq!(sport.title, "2023 Obsidian Flames Charizard ex #125");
        let aspects = on_us(&card("sport", "Baseball", None), &sport);
        assert_eq!(aspects["Player/Athlete"], json!(["Charizard ex"]));
        assert_eq!(aspects["Sport"], json!(["Baseball"]));
        let aspects = on_us(&card("tcg", "Pokemon", None), &tcg);
        assert_eq!(aspects["Game"], json!(["Pokémon TCG"]));
        let hockey = card("sport", "Hockey", None);
        assert_eq!(
            on_us(&hockey, &plan(&hockey).unwrap())["Sport"],
            json!(["Ice Hockey"])
        );
    }

    #[test]
    fn slab_cards_are_typed_by_their_game_and_comics_by_their_type() {
        assert_eq!(
            plan(&card("slab", "Basketball", None)).unwrap().kind,
            Kind::Sport
        );
        assert_eq!(
            plan(&card("slab", "YuGiOh!", None)).unwrap().kind,
            Kind::Tcg
        );
        assert_eq!(
            plan(&card("slab", "Comics", None)).unwrap().kind,
            Kind::Comic
        );
        assert!(plan(&card("slab", "", None)).is_err());
        assert_eq!(plan(&card("comics", "", None)).unwrap().kind, Kind::Comic);
        let mut unknown = card("tcg", "Pokemon", None);
        unknown.card.name.clear();
        assert!(plan(&unknown).is_err());
    }

    fn comic(slab: Option<(&str, &str, &str)>) -> ItemSummary {
        let mut item = card("comics", "Comics", slab);
        item.card = CardFields {
            name: "Amazing Spider-Man".into(),
            set_name: "Marvel".into(),
            card_number: "300".into(),
            year: "May 1988".into(),
            series: "1988-05".into(),
            subcategory: "Comics".into(),
            ..Default::default()
        };
        item
    }

    #[test]
    fn comics_list_as_single_issues() {
        let raw = plan(&comic(None)).unwrap();
        assert_eq!(raw.title, "Amazing Spider-Man #300 1988 Marvel");
        assert_eq!(
            (raw.kind.category(), raw.kind.search_category()),
            ("259104", "63")
        );
        assert_eq!(
            condition(&raw, CardCondition::VeryGood),
            ("USED_GOOD", json!([]))
        );
        let aspects = on_us(&comic(None), &raw);
        assert_eq!(aspects["Series Title"], json!(["Amazing Spider-Man"]));
        assert_eq!(aspects["Issue Number"], json!(["300"]));
        assert_eq!(aspects["Publisher"], json!(["Marvel"]));
        assert_eq!(aspects["Publication Year"], json!(["1988"]));
        assert_eq!(aspects["Era"], json!(["Copper Age (1984-1991)"]));
        assert!(!aspects.contains_key("Grade"));
        assert!(description(&comic(None), &raw, US.words).contains("the comic you will receive"));

        // CGC grades in tenths; the grade goes in item specifics, as comics have no descriptors.
        let slab = comic(Some(("CGC", "NM/M 9.8", "1234567001")));
        let graded = plan(&slab).unwrap();
        assert_eq!(graded.title, "Amazing Spider-Man #300 1988 Marvel CGC 9.8");
        assert_eq!(graded.condition_label(), "Graded · CGC 9.8");
        assert_eq!(
            condition(&graded, CardCondition::Poor),
            ("LIKE_NEW", json!([]))
        );
        let aspects = on_us(&slab, &graded);
        assert_eq!(
            aspects["Professional Grader"],
            json!(["Certified Guaranty Company (CGC)"])
        );
        assert_eq!(aspects["Grade"], json!(["9.8 Near Mint/Mint"]));
        assert_eq!(aspects["Certification Number"], json!(["1234567001"]));
        let low = plan(&comic(Some(("CBCS", "1.8", "")))).unwrap();
        assert_eq!(low.graded.unwrap().grade, "1.8");
        assert_eq!(
            offer(&slab, &graded, "cl-1", &EbaySettings::default(), US, 300.0)["categoryId"],
            "259104"
        );
    }

    #[test]
    fn long_titles_drop_the_least_useful_words_first() {
        let mut item = card("tcg", "Magic The Gathering", Some(("BGS", "9", "")));
        item.card.name = "Jace, the Mind Sculptor".into();
        item.card.set_name = "Worldwake Prerelease Promos".into();
        let title = |item: &ItemSummary| plan(item).unwrap().title;
        assert_eq!(
            title(&item),
            "2023 MTG Worldwake Prerelease Promos Jace, the Mind Sculptor #125 BGS 9"
        );
        item.card.set_name += " and a long name";
        assert_eq!(
            title(&item),
            "Worldwake Prerelease Promos and a long name Jace, the Mind Sculptor #125 BGS 9"
        );
        // What still fits comes back, instead of every part that was tried before it going too.
        item.card.set_name += " that goes on and on";
        assert_eq!(title(&item), "2023 MTG Jace, the Mind Sculptor #125 BGS 9");
        item.card.name = "word ".repeat(30);
        assert!(title(&item).chars().count() <= MAX_TITLE);
    }

    #[test]
    fn skus_are_short_and_plain_and_one_sites() {
        let session = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";
        assert_eq!(sku(session, "a1b2c3", US), "cl-1b4e28ba-a1b2c3");
        assert_eq!(
            sku(session, "a1b2c3", site_of("EBAY_DE")),
            "cl-1b4e28ba-de-a1b2c3"
        );
        assert_eq!(sku("s", &"f".repeat(80), US).len(), MAX_SKU);
    }

    /// A label of the seller's own is plain enough to be part of an address, and never one of Cardloader's.
    #[test]
    fn a_label_of_the_sellers_own_is_plain() {
        assert_eq!(own_sku("  "), Ok(String::new()));
        assert_eq!(own_sku(" BOX1-002_a.3 "), Ok("BOX1-002_a.3".into()));
        assert!(own_sku(&"a".repeat(MAX_SKU)).is_ok());
        for refused in [
            &*"a".repeat(MAX_SKU + 1),
            "a/b",
            "a b",
            "ä1",
            "..",
            "CL-1b4e28ba-a1",
        ] {
            assert!(own_sku(refused).is_err(), "{refused}");
        }
    }

    /// A description in the seller's own wording: their text as plain text, the card's parts where they are
    /// named, a line that would say nothing left out, and Cardloader's own description where it is asked for.
    #[test]
    fn a_description_is_written_from_the_sellers_wording() {
        let item = card("tcg", "Pokemon", Some(("PSA", "10", "87654321")));
        let listing = plan(&item).unwrap();
        let own = description(&item, &listing, US.words);
        assert_eq!(
            described(&item, &listing, US.words, ""),
            own,
            "none: as ever"
        );
        let wording = "Fast & tracked <b>shipping</b>\n{name} from {{set}}, no. {number}\nTeam: {team}\n\
                       Certificate {certificate}\n\n\n{Details} Thanks {for looking\n\nSigned by {nobody}";
        assert_eq!(
            described(&item, &listing, US.words, wording),
            format!(
                "<p>Fast &amp; tracked &lt;b&gt;shipping&lt;/b&gt;<br>Charizard ex from Obsidian Flames, no. 125<br>\
                 Certificate 87654321</p>{own}<p>Thanks {{for looking</p>"
            )
        );
        assert_eq!(
            described_text(&item, &listing, US.words, wording),
            "Fast & tracked <b>shipping</b>\nCharizard ex from Obsidian Flames, no. 125\nCertificate 87654321\n\n\
             2023 Pokemon Obsidian Flames Charizard ex #125 PSA 10\n• Set: Obsidian Flames\n• Number: 125\n\
             • Year: 2023\n• Graded: PSA 10, certificate 87654321\n\
             The pictures show the card you will receive.\n\nThanks {for looking"
        );
        // A wording that says nothing of this card leaves Cardloader's description: eBay needs one.
        assert_eq!(described(&item, &listing, US.words, "Team: {team}\n"), own);

        // A listing's own wording goes before the one in Settings.
        let cfg = EbaySettings {
            description: " Every listing \n".into(),
            ..EbaySettings::default()
        };
        assert_eq!(description_template(&item, &cfg), "Every listing");
        let mut one = item.clone();
        one.listing_plan.description = "Only this one".into();
        assert_eq!(description_template(&one, &cfg), "Only this one");
        let entry = inventory_item(&one, &listing, "a", &cfg, US, CardCondition::NearMint, &[]);
        assert_eq!(entry["product"]["description"], "<p>Only this one</p>");
        assert_eq!(
            offer(&item, &listing, "a", &cfg, US, 5.0)["listingDescription"],
            "<p>Every listing</p>"
        );
        assert_ne!(
            fingerprint(&item, &listing, &cfg, US, CardCondition::NearMint, 5.0),
            fingerprint(
                &item,
                &listing,
                &EbaySettings::default(),
                US,
                CardCondition::NearMint,
                5.0
            ),
            "a listing made before the wording reads as changed"
        );
        assert_eq!(own_description(" a  \n\n b \n \n"), "a\n\n b");
        assert_eq!(
            own_description(&"x".repeat(MAX_DESCRIPTION_TEMPLATE + 5)).len(),
            MAX_DESCRIPTION_TEMPLATE
        );
    }

    /// Who made a card, its language, where it was made, whether it is signed and vintage: said only when
    /// someone gave them, and in each site's own words.
    #[test]
    fn what_is_said_of_the_card_itself_is_in_the_sites_words() {
        let mut card = card("sport", "Soccer", None);
        let listing = plan(&card).unwrap();
        let said = |card: &ItemSummary, site: &str| {
            let all = super::aspects(card, &listing, site_of(site).words);
            let of = |name: &str| all.get(name).map(|v| v[0].as_str().unwrap().to_string());
            let w = site_of(site).words;
            [
                w.manufacturer,
                w.language,
                w.country,
                w.autographed,
                w.vintage,
            ]
            .map(of)
        };
        assert_eq!(said(&card, "EBAY_US"), [None, None, None, None, None]);
        assert!(!on_us(&card, &listing).contains_key("Autographed"));

        card.card.brand = "Panini".into();
        card.card.features = "Prizm Auto".into();
        card.listing_plan = crate::model::ListingPlan {
            language: "ja".into(),
            country: "US".into(),
            vintage: Some(false),
            ..Default::default()
        };
        let all = |values: [&str; 5]| values.map(|v| Some(v.to_string()));
        assert_eq!(
            said(&card, "EBAY_US"),
            all(["Panini", "Japanese", "United States", "Yes", "No"])
        );
        let us = on_us(&card, &listing);
        assert!(us.contains_key("Country of Origin") && !us.contains_key("Ursprungsland"));
        let german = super::aspects(&card, &listing, site_of("EBAY_DE").words);
        assert_eq!(german["Hersteller"], json!(["Panini"]));
        assert_eq!(german["Sprache"], json!(["Japanisch"]));
        assert_eq!(german["Ursprungsland"], json!(["USA"]));
        assert_eq!(german["Mit Autogramm"], json!(["Ja"]));
        assert_eq!(german["Vintage"], json!(["Nein"]));
        assert_eq!(
            said(&card, "EBAY_FR"),
            all(["Panini", "Japonais", "États-Unis", "Oui", "Non"])
        );
        // ebay.be writes Dutch as ebay.nl does, but for who made the card.
        assert_eq!(said(&card, "EBAY_NL")[0], Some("Panini".into()));
        let belgian = super::aspects(&card, &listing, site_of("EBAY_BE").words);
        assert_eq!(belgian["Fabrikant"], json!(["Panini"]));
        assert!(!belgian.contains_key("Merk"));
        assert_eq!(belgian["Gesigneerd"], json!(["Ja"]));
        assert_eq!(
            site_of("EBAY_BE").words.set,
            site_of("EBAY_NL").words.set,
            "the rest is ebay.nl's"
        );

        // What the seller says of the autograph goes before the card's features; a code a newer version kept
        // says nothing here.
        card.listing_plan.autographed = Some(false);
        card.listing_plan.country = "QQ".into();
        assert_eq!(
            said(&card, "EBAY_PL"),
            [
                Some("Panini"),
                Some("Japoński"),
                None,
                Some("Nie"),
                Some("Nie")
            ]
            .map(|v| v.map(String::from))
        );

        // A trading card gets them too, a comic none.
        let mut pokemon = self::card("tcg", "Pokemon", None);
        pokemon.listing_plan.language = "ko".into();
        let tcg = on_us(&pokemon, &plan(&pokemon).unwrap());
        assert_eq!(tcg["Language"], json!(["Korean"]));
        let mut book = comic(None);
        book.listing_plan.language = "en".into();
        book.card.brand = "Marvel".into();
        let comic = on_us(&book, &plan(&book).unwrap());
        assert!(!comic.contains_key("Language") && !comic.contains_key("Manufacturer"));
    }

    #[test]
    fn a_listing_on_ebay_de_is_in_german_and_euros() {
        let de = site_of("EBAY_DE");
        let mut item = card("tcg", "One Piece", None);
        item.price = Some(20.0);
        item.price_currency = "EUR".into();
        let listing = plan(&item).unwrap();
        let entry = inventory_item(
            &item,
            &listing,
            "cl-1-de-a",
            &EbaySettings::default(),
            de,
            CardCondition::Excellent,
            &[],
        );
        assert_eq!(entry["locale"], "de_DE");
        let specifics = &entry["product"]["aspects"];
        assert_eq!(specifics["Spiel"], json!(["One Piece Sammelkartenspiel"]));
        assert_eq!(specifics["Kartenname"], json!(["Charizard ex"]));
        assert_eq!(specifics["Edition"], json!(["Obsidian Flames"]));
        assert_eq!(specifics["Kartennummer"], json!(["125"]));
        assert!(specifics.get("Game").is_none());
        assert_eq!(
            entry["conditionDescriptors"],
            json!([{"name": "40001", "values": ["400015"]}]),
            "the same descriptors on every site"
        );
        let description = entry["product"]["description"].as_str().unwrap();
        assert!(
            description.contains("<li>Nummer: 125</li>"),
            "{description}"
        );
        assert!(description.contains("die Sie erhalten"));

        let cfg = EbaySettings {
            marketplace: "EBAY_DE".into(),
            ..Default::default()
        };
        let offer = offer(&item, &listing, "cl-1-de-a", &cfg, de, 19.9);
        assert_eq!(offer["marketplaceId"], "EBAY_DE");
        assert_eq!(offer["categoryId"], "183454");
        assert_eq!(
            offer["pricingSummary"]["price"],
            json!({"value": "19.90", "currency": "EUR"})
        );
        // The card's euro price is its price there; on ebay.com it has none.
        let on_de = super::preview(&item, &[], de, &cfg);
        assert_eq!((on_de.price, &*on_de.currency), (Some(20.0), "EUR"));
        assert_eq!(preview(&item).price, None);

        let soccer = card("sport", "Soccer", None);
        let specifics = super::aspects(&soccer, &plan(&soccer).unwrap(), de.words);
        assert_eq!(specifics["Sportart"], json!(["Fußball"]));
        assert_eq!(specifics["Spieler/Sportler"], json!(["Charizard ex"]));

        let slab = comic(Some(("CGC", "NM/M 9.8", "1234567001")));
        let specifics = super::aspects(&slab, &plan(&slab).unwrap(), de.words);
        assert_eq!(specifics["Serie"], json!(["Amazing Spider-Man"]));
        assert_eq!(specifics["Epoche"], json!(["Copper Age (1984-1991)"]));
        assert_eq!(
            specifics["Bewertung"],
            json!(["9.8 NM/M Near Mint/Mint (Zustand 0)"])
        );
        assert_eq!(
            specifics["Bewertungsexperte"],
            json!(["Certified Guaranty Company (CGC)"])
        );
    }

    #[test]
    fn the_offer_uses_the_setup_and_the_price() {
        let item = card("tcg", "Pokemon", None);
        let listing = plan(&item).unwrap();
        let cfg = EbaySettings {
            fulfillment_policy_id: "f1".into(),
            payment_policy_id: "p1".into(),
            return_policy_id: "r1".into(),
            location_key: "home".into(),
            ..Default::default()
        };
        assert_eq!(setup_missing(&cfg), None);
        let offer = offer(&item, &listing, "cl-1", &cfg, US, 12.5);
        assert_eq!(
            offer["pricingSummary"]["price"],
            json!({"value": "12.50", "currency": "USD"})
        );
        assert_eq!(offer["listingPolicies"]["returnPolicyId"], "r1");
        assert_eq!(offer["merchantLocationKey"], "home");
        assert_eq!(offer["categoryId"], "183454");
        let preview = preview(&item);
        assert_eq!(preview.price, Some(12.5));
        assert_eq!(preview.condition.as_deref(), Some("Ungraded"));
        assert!(setup_missing(&EbaySettings::default()).is_some());
    }

    #[test]
    fn a_start_goes_onto_the_offer_ebay_has() {
        let theirs = json!({
            "offerId": "9", "sku": "cl-1", "marketplaceId": "EBAY_DE", "format": "FIXED_PRICE",
            "status": "UNPUBLISHED", "listing": {"listingStatus": "NOT_LISTED"},
            "availableQuantity": 1, "categoryId": "183454", "listingDuration": "GTC",
            "listingPolicies": {"fulfillmentPolicyId": "f1"}, "merchantLocationKey": "home",
            "pricingSummary": {"price": {"value": "12.50", "currency": "EUR"}},
            "tax": {"applyTax": false},
        });
        let start = chrono::DateTime::parse_from_rfc3339("2026-12-18T10:00:00+01:00")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let update = starting_at(theirs.clone(), Some(start));
        assert_eq!(update["listingStartDate"], "2026-12-18T09:00:00Z");
        // What an update takes stays as eBay had it, also a field Cardloader never sets.
        for kept in [
            "availableQuantity",
            "categoryId",
            "listingDuration",
            "listingPolicies",
            "merchantLocationKey",
            "pricingSummary",
            "tax",
        ] {
            assert_eq!(update[kept], theirs[kept], "{kept}");
        }
        // What eBay adds when it returns an offer is no part of an update.
        for added in [
            "offerId",
            "sku",
            "marketplaceId",
            "format",
            "status",
            "listing",
        ] {
            assert!(update.get(added).is_none(), "{added}");
        }
        // No start: the one it had comes off.
        let now = starting_at(update, None);
        assert!(now.get("listingStartDate").is_none());
        assert_eq!(now["pricingSummary"], theirs["pricingSummary"]);
    }
}
